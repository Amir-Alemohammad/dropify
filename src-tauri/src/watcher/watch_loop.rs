use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Instant;

use notify_debouncer_full::DebounceEventResult;
use tracing::{info, warn};

use super::watch_message::WatchMessage;
use super::watch_source_keeper::{SourceReport, WatchSourceKeeper};
use super::{DownloadSettler, WatchEventMapper, WatcherDeps};
use crate::types::{SettleOutcome, WatchChange, WatchStartMode};

/// The body of the `folder-watcher` thread: feeds OS events or polls into the settler and asks
/// the library to rescan when something settles or goes away. The source keeper keeps the
/// folder followed and the health up to date.
pub struct WatchLoop {
    deps: WatcherDeps,
    settler: DownloadSettler,
    keeper: WatchSourceKeeper,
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
            keeper: WatchSourceKeeper::new(folder, deps.clone(), events_in),
            deps,
            settler,
            messages,
            rescan_needed: false,
        }
    }

    /// Picks the first source and holds recent files (R97). Runs on the caller's thread, so
    /// that when it returns the watch is up and in-progress downloads are already pending:
    /// the start-up scan can follow at once.
    pub fn prepare(&mut self, mode: WatchStartMode) {
        let report = self.keeper.prepare(mode);
        self.apply_report(report);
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

    fn watch_errors(&mut self, errors: Vec<notify::Error>) {
        errors
            .iter()
            .for_each(|error| warn!(%error, "file watch error"));
        if let Some(first) = errors.into_iter().next() {
            let report = self.keeper.watch_failed(first);
            self.apply_report(report);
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

    fn apply_report(&mut self, report: SourceReport) {
        for path in &report.hold {
            self.settler.observe_polled(path);
        }
        self.rescan_needed |= report.rescan;
    }

    fn tick(&mut self) {
        let report = self.keeper.maintain();
        self.apply_report(report);
        self.settle_downloads();
        self.rescan_if_needed();
        self.deps.sink.tick();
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
        if !wanted || !self.keeper.can_scan() {
            return;
        }
        match self.deps.library.scan_for_watcher() {
            Ok(ids) if ids.is_empty() => {}
            Ok(ids) => self.deps.sink.push(ids),
            Err(error) => warn!(%error, "the watcher's rescan failed"),
        }
    }
}
