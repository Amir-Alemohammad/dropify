use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Instant;

use notify_debouncer_full::DebounceEventResult;
use tracing::{info, warn};

use super::watch_message::WatchMessage;
use super::watch_source::WatchSource;
use super::{
    DownloadSettler, FolderPoller, FolderSnapshot, NativeWatch, WatchEventMapper, WatchFailure,
    WatcherDeps,
};
use crate::types::{SettleOutcome, WatchChange, WatchStartMode};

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
    /// False while polling is pinned (tests): the OS watch is not tried again.
    retry_native: bool,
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
            retry_native: true,
        }
    }

    /// Picks the first source and seeds the settler (R97). Runs on the caller's thread, so
    /// that when it returns the watch is up and in-progress downloads are already pending:
    /// the start-up scan can follow at once.
    pub fn prepare(&mut self, mode: WatchStartMode) {
        match mode {
            WatchStartMode::Native => {
                if let Err(failure) = self.start_native() {
                    self.fall_back(&failure);
                }
            }
            WatchStartMode::Polling => {
                self.retry_native = false;
                self.enter_polling(&WatchFailure::InotifyLimit);
            }
        }
    }

    pub fn run(mut self) {
        let mut next_tick = Instant::now() + self.deps.timing.tick;
        while self.wait_until(next_tick) {
            if Instant::now() >= next_tick {
                self.tick();
                next_tick = Instant::now() + self.deps.timing.tick;
            }
        }
        self.finish();
    }

    /// Waits for a message or the deadline; false when the loop should end.
    fn wait_until(&mut self, deadline: Instant) -> bool {
        let wait = deadline.saturating_duration_since(Instant::now());
        match self.messages.recv_timeout(wait) {
            Ok(WatchMessage::Events(result)) => {
                self.handle_events(result);
                true
            }
            Ok(WatchMessage::Stop) | Err(RecvTimeoutError::Disconnected) => false,
            Err(RecvTimeoutError::Timeout) => true,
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
            Err(errors) => self.watch_errors(errors),
        }
    }

    /// An error the OS watch reports after it started: poll instead, and say why (R100).
    fn watch_errors(&mut self, errors: Vec<notify::Error>) {
        errors
            .iter()
            .for_each(|error| warn!(%error, "file watch error"));
        let Some(first) = errors.into_iter().next() else {
            return;
        };
        if matches!(self.source, WatchSource::Native(_)) && self.folder.is_dir() {
            self.enter_polling(&WatchFailure::from(first));
        }
    }

    fn apply(&mut self, change: WatchChange) {
        match change {
            WatchChange::Activity(path, activity) => {
                self.settler.observe(&path, activity);
            }
            WatchChange::Gone(path) => self.settler.forget(&path),
            WatchChange::RescanNeeded => self.rescan_needed = true,
        }
    }

    fn tick(&mut self) {
        self.maintain_source();
        self.settle_downloads();
        self.rescan_if_needed();
    }

    fn maintain_source(&mut self) {
        if !self.folder.is_dir() {
            if !matches!(self.source, WatchSource::Missing { .. }) || self.reason_is_stale() {
                self.enter_missing();
            }
            return;
        }
        match self.source {
            WatchSource::Missing { retry_at } => self.retry_missing(retry_at),
            WatchSource::Polling { .. } => {
                self.poll_folder();
                self.retry_native_from_polling();
            }
            WatchSource::Native(_) => {}
        }
    }

    /// A waiting source whose folder is gone again must say "missing", not an older reason.
    fn reason_is_stale(&self) -> bool {
        self.deps.health.error().as_deref() != Some(&WatchFailure::FolderMissing.message())
    }

    fn retry_missing(&mut self, retry_at: Instant) {
        if Instant::now() < retry_at {
            return;
        }
        match self.start_native() {
            Ok(()) => self.rescan_needed = true,
            Err(failure) => self.fall_back(&failure),
        }
    }

    fn retry_native_from_polling(&mut self) {
        let WatchSource::Polling {
            retry_at: Some(retry_at),
            ..
        } = self.source
        else {
            return;
        };
        if Instant::now() < retry_at {
            return;
        }
        match self.start_native() {
            Ok(()) => self.rescan_needed = true,
            Err(failure) => self.keep_polling(&failure),
        }
    }

    /// Starts the OS watch and seeds the settler (R97).
    fn start_native(&mut self) -> Result<(), WatchFailure> {
        let watch = NativeWatch::start(
            &self.folder,
            self.deps.timing.debounce,
            self.events_in.clone(),
        )?;
        self.source = WatchSource::Native(watch);
        self.seed_recent_downloads();
        self.report(self.deps.health.set_watching());
        Ok(())
    }

    /// The OS watch could not start: poll while the folder exists (R100), else wait for it.
    fn fall_back(&mut self, failure: &WatchFailure) {
        if self.folder.is_dir() {
            self.enter_polling(failure);
        } else {
            self.enter_missing();
        }
    }

    fn enter_polling(&mut self, failure: &WatchFailure) {
        let started = FolderPoller::start(
            &self.folder,
            self.deps.limits,
            self.deps.timing.poll_interval,
        );
        match started {
            Ok(poller) => {
                self.source = WatchSource::Polling {
                    poller,
                    retry_at: self.next_native_retry(),
                };
                self.seed_recent_downloads();
                self.rescan_needed = true;
                self.report(self.deps.health.set_failed(&failure.message()));
            }
            Err(_) if !self.folder.is_dir() => self.enter_missing(),
            Err(_) => self.wait_with(failure),
        }
    }

    /// Still polling after a failed retry of the OS watch; the reason is refreshed.
    fn keep_polling(&mut self, failure: &WatchFailure) {
        let next = self.next_native_retry();
        if let WatchSource::Polling { retry_at, .. } = &mut self.source {
            *retry_at = next;
        }
        self.report(self.deps.health.set_failed(&failure.message()));
    }

    fn next_native_retry(&self) -> Option<Instant> {
        self.retry_native
            .then(|| Instant::now() + self.deps.timing.poll_interval)
    }

    /// Makes recently modified files pending before any scan walks them (R97): a download
    /// already going on when the watch (re)starts has no event the watcher could have seen.
    fn seed_recent_downloads(&mut self) {
        let Ok(snapshot) = FolderSnapshot::take(&self.folder, self.deps.limits) else {
            return;
        };
        for path in snapshot.modified_within(self.deps.timing.give_up_after) {
            self.settler.observe_polled(&path);
        }
    }

    fn enter_missing(&mut self) {
        self.wait_with(&WatchFailure::FolderMissing);
    }

    /// Nothing can be followed right now; the OS watch is tried again after `poll_interval`.
    fn wait_with(&mut self, failure: &WatchFailure) {
        self.source = WatchSource::Missing {
            retry_at: Instant::now() + self.deps.timing.poll_interval,
        };
        self.report(self.deps.health.set_failed(&failure.message()));
    }

    fn poll_folder(&mut self) {
        let WatchSource::Polling { poller, .. } = &mut self.source else {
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
            Err(error) => self.report_poll_error(error),
        }
    }

    /// The folder was checked just before, so the real reason is kept.
    fn report_poll_error(&self, error: crate::errors::AppError) {
        let failure = WatchFailure::Other(error.to_string());
        self.report(self.deps.health.set_failed(&failure.message()));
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
        let wanted = std::mem::take(&mut self.rescan_needed);
        // With the folder missing there is nothing to scan; recovery asks for a rescan itself.
        if !wanted || matches!(self.source, WatchSource::Missing { .. }) {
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
