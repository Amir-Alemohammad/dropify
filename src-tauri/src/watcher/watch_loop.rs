use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Instant;

use notify_debouncer_full::DebounceEventResult;
use tracing::{info, warn};

use super::watch_message::WatchMessage;
use super::watch_source::WatchSource;
use super::{
    DownloadSettler, FolderPoller, NativeWatch, WatchEventMapper, WatchFailure, WatcherDeps,
};
use crate::types::{FileActivity, SettleOutcome, WatchChange};

/// How the loop picks its first source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartMode {
    /// Try the OS watch; fall back when it fails.
    Native,
    /// Poll from the start (tests drive the fallback without exhausting inotify).
    Polling,
}

/// The body of the `folder-watcher` thread: feeds OS events or polls into the settler, asks the
/// library to rescan when something settles or goes away, and keeps the watch healthy.
pub struct WatchLoop {
    folder: PathBuf,
    deps: WatcherDeps,
    settler: DownloadSettler,
    source: WatchSource,
    events_in: Sender<WatchMessage>,
    messages: Receiver<WatchMessage>,
    rescan_needed: bool,
}

impl WatchLoop {
    pub fn new(
        folder: PathBuf,
        deps: WatcherDeps,
        events_in: Sender<WatchMessage>,
        messages: Receiver<WatchMessage>,
    ) -> Self {
        let settler = DownloadSettler::new(deps.clock.clone(), deps.probe.clone())
            .with_pending(deps.pending.clone())
            .with_windows(deps.timing.stable_for, deps.timing.give_up_after)
            .with_min_bytes(deps.limits.min_bytes);
        Self {
            folder,
            deps,
            settler,
            source: WatchSource::Missing {
                retry_at: Instant::now(),
            },
            events_in,
            messages,
            rescan_needed: false,
        }
    }

    pub fn run(mut self, mode: StartMode) {
        self.begin(mode);
        while self.wait_for_work() {
            self.tick();
        }
        self.finish();
    }

    /// Waits for a message or the next tick; false when the loop should end.
    fn wait_for_work(&mut self) -> bool {
        match self.messages.recv_timeout(self.deps.timing.tick) {
            Ok(WatchMessage::Events(result)) => {
                self.handle_events(result);
                true
            }
            Ok(WatchMessage::Stop) | Err(RecvTimeoutError::Disconnected) => false,
            Err(RecvTimeoutError::Timeout) => true,
        }
    }

    fn begin(&mut self, mode: StartMode) {
        match mode {
            StartMode::Native => self.try_native(false),
            StartMode::Polling => self.enter_polling(&WatchFailure::InotifyLimit),
        }
    }

    fn finish(&mut self) {
        self.deps.pending.clear();
        if self.deps.health.set_stopped() {
            self.deps.library.publish_folder_status();
        }
    }

    fn handle_events(&mut self, result: DebounceEventResult) {
        match result {
            Ok(events) => events
                .iter()
                .flat_map(|event| WatchEventMapper::map(event))
                .for_each(|change| self.apply(change)),
            Err(errors) => errors
                .iter()
                .for_each(|error| warn!(%error, "file watch error")),
        }
    }

    fn apply(&mut self, change: WatchChange) {
        match change {
            WatchChange::Activity(path, activity) => self.observe(&path, activity),
            WatchChange::Gone(path) => self.settler.forget(&path),
            WatchChange::RescanNeeded => self.rescan_needed = true,
        }
    }

    fn observe(&mut self, path: &std::path::Path, activity: FileActivity) {
        self.settler.observe(path, activity);
    }

    fn tick(&mut self) {
        self.maintain_source();
        self.settle_downloads();
        self.rescan_if_needed();
    }

    fn maintain_source(&mut self) {
        if matches!(self.source, WatchSource::Missing { .. }) {
            self.retry_if_due();
        } else if !self.folder.is_dir() {
            self.enter_missing();
        } else if matches!(self.source, WatchSource::Polling(_)) {
            self.poll_folder();
        }
    }

    fn retry_if_due(&mut self) {
        let WatchSource::Missing { retry_at } = self.source else {
            return;
        };
        if Instant::now() >= retry_at && self.folder.is_dir() {
            self.try_native(true);
        }
    }

    /// Starts the OS watch; on failure falls back to polling or waits for the folder.
    fn try_native(&mut self, rescan_after: bool) {
        let started = NativeWatch::start(
            &self.folder,
            self.deps.timing.debounce,
            self.events_in.clone(),
        );
        match started {
            Ok(watch) => {
                self.source = WatchSource::Native(watch);
                self.rescan_needed |= rescan_after;
                self.report(self.deps.health.set_watching());
            }
            Err(WatchFailure::InotifyLimit) => self.enter_polling(&WatchFailure::InotifyLimit),
            Err(failure) => self.enter_missing_with(&failure),
        }
    }

    fn enter_polling(&mut self, failure: &WatchFailure) {
        match FolderPoller::start(
            &self.folder,
            self.deps.limits,
            self.deps.timing.poll_interval,
        ) {
            Ok(poller) => {
                self.source = WatchSource::Polling(poller);
                self.rescan_needed = true;
                self.report(self.deps.health.set_failed(&failure.message()));
            }
            Err(_) => self.enter_missing(),
        }
    }

    fn enter_missing(&mut self) {
        self.enter_missing_with(&WatchFailure::FolderMissing);
    }

    fn enter_missing_with(&mut self, failure: &WatchFailure) {
        self.source = WatchSource::Missing {
            retry_at: Instant::now() + self.deps.timing.poll_interval,
        };
        self.report(self.deps.health.set_failed(&failure.message()));
    }

    fn poll_folder(&mut self) {
        let WatchSource::Polling(poller) = &mut self.source else {
            return;
        };
        match poller.poll_if_due(&self.folder, self.deps.limits) {
            Ok(Some(changes)) => {
                self.rescan_needed |= changes.any_vanished;
                for path in &changes.appeared_or_changed {
                    self.settler.observe_polled(path);
                }
            }
            Ok(None) => {}
            Err(_) => self.enter_missing(),
        }
    }

    fn settle_downloads(&mut self) {
        for outcome in self.settler.poll() {
            match outcome {
                SettleOutcome::Settled(_) => self.rescan_needed = true,
                SettleOutcome::GaveUp(path) => {
                    info!(path = %path.display(), "download did not settle; not listed");
                }
                SettleOutcome::Pending | SettleOutcome::Ignored => {}
            }
        }
    }

    /// At most one scan per tick, however many things asked for it.
    fn rescan_if_needed(&mut self) {
        if !std::mem::take(&mut self.rescan_needed) {
            return;
        }
        match self.deps.library.scan_for_watcher() {
            Ok(ids) if ids.is_empty() => {}
            Ok(ids) => self.deps.sink.push(ids),
            Err(error) => warn!(%error, "the watcher's rescan failed"),
        }
    }

    fn report(&self, changed: bool) {
        if changed {
            self.deps.library.publish_folder_status();
        }
    }
}
