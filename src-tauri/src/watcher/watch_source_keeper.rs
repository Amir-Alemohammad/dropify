use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Instant;

use super::watch_message::WatchMessage;
use super::watch_source::WatchSource;
use super::{FolderPoller, FolderSnapshot, WatchFailure, WatcherDeps};
use crate::errors::AppError;
use crate::types::WatchStartMode;

/// What the source keeper asks the watch loop to do after a step.
#[derive(Debug, Default)]
pub struct SourceReport {
    /// Files that may be downloads in progress: the settler holds them (R97).
    pub hold: Vec<PathBuf>,
    /// The library should be rescanned.
    pub rescan: bool,
}

/// Keeps the folder followed: the OS watch while it works, polling while it does not (any
/// failure while the folder exists, R100), and waiting while the folder is gone. Retries the OS
/// watch every `poll_interval` and reports its health.
pub struct WatchSourceKeeper {
    folder: PathBuf,
    deps: WatcherDeps,
    events_in: Sender<WatchMessage>,
    source: WatchSource,
    /// False while polling is pinned (tests): the OS watch is not tried again.
    retry_native: bool,
    report: SourceReport,
}

impl WatchSourceKeeper {
    pub fn new(folder: PathBuf, deps: WatcherDeps, events_in: Sender<WatchMessage>) -> Self {
        Self {
            folder,
            deps,
            events_in,
            source: WatchSource::Missing {
                retry_at: Instant::now(),
            },
            retry_native: true,
            report: SourceReport::default(),
        }
    }

    /// Picks the first source (R97: the caller holds the reported files before any scan).
    pub fn prepare(&mut self, mode: WatchStartMode) -> SourceReport {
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
        std::mem::take(&mut self.report)
    }

    /// One tick: checks the folder, polls or retries the OS watch as due.
    pub fn maintain(&mut self) -> SourceReport {
        if !self.folder.is_dir() {
            if !matches!(self.source, WatchSource::Missing { .. }) || self.reason_is_stale() {
                self.enter_missing();
            }
        } else {
            match self.source {
                WatchSource::Missing { retry_at } => self.retry_missing(retry_at),
                WatchSource::Polling { .. } => {
                    self.poll_folder();
                    self.retry_native_from_polling();
                }
                WatchSource::Native(_) => {}
            }
        }
        std::mem::take(&mut self.report)
    }

    /// An error the OS watch reports after it started: poll instead, and say why (R100).
    pub fn watch_failed(&mut self, error: notify::Error) -> SourceReport {
        if matches!(self.source, WatchSource::Native(_)) && self.folder.is_dir() {
            self.enter_polling(&WatchFailure::from(error));
        }
        std::mem::take(&mut self.report)
    }

    /// With the folder missing there is nothing to scan; recovery asks for a rescan itself.
    pub fn can_scan(&self) -> bool {
        !matches!(self.source, WatchSource::Missing { .. })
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
            Ok(()) => self.report.rescan = true,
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
            Ok(()) => self.report.rescan = true,
            Err(failure) => self.keep_polling(&failure),
        }
    }

    /// Starts the OS watch first, then lists the recent files, so nothing falls between.
    fn start_native(&mut self) -> Result<(), WatchFailure> {
        let watch = self.deps.starter.start(
            &self.folder,
            self.deps.timing.debounce,
            self.events_in.clone(),
        )?;
        self.source = WatchSource::Native(watch);
        if let Ok(snapshot) = FolderSnapshot::take(&self.folder, self.deps.limits) {
            self.hold_recent(&snapshot);
        }
        self.publish(self.deps.health.set_watching());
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
                self.hold_recent(poller.snapshot());
                self.source = WatchSource::Polling {
                    poller,
                    retry_at: self.next_native_retry(),
                };
                self.report.rescan = true;
                self.publish(self.deps.health.set_failed(&failure.message()));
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
        self.publish(self.deps.health.set_failed(&failure.message()));
    }

    fn next_native_retry(&self) -> Option<Instant> {
        self.retry_native
            .then(|| Instant::now() + self.deps.timing.poll_interval)
    }

    /// Files modified recently may be downloads already going on, with no event to show it.
    fn hold_recent(&mut self, snapshot: &FolderSnapshot) {
        let recent = snapshot.modified_within(self.deps.timing.give_up_after);
        self.report.hold.extend(recent);
    }

    fn enter_missing(&mut self) {
        self.wait_with(&WatchFailure::FolderMissing);
    }

    /// Nothing can be followed right now; the OS watch is tried again after `poll_interval`.
    fn wait_with(&mut self, failure: &WatchFailure) {
        self.source = WatchSource::Missing {
            retry_at: Instant::now() + self.deps.timing.poll_interval,
        };
        self.publish(self.deps.health.set_failed(&failure.message()));
    }

    fn poll_folder(&mut self) {
        let WatchSource::Polling { poller, .. } = &mut self.source else {
            return;
        };
        match poller.poll_if_due(&self.folder, self.deps.limits) {
            Ok(Some(changes)) => {
                self.report.rescan |= changes.any_vanished;
                self.report.hold.extend(changes.appeared_or_changed);
            }
            Ok(None) => {}
            Err(error) => self.report_poll_error(error),
        }
    }

    /// The folder was checked just before, so the real reason is kept.
    fn report_poll_error(&self, error: AppError) {
        let failure = WatchFailure::Other(error.to_string());
        self.publish(self.deps.health.set_failed(&failure.message()));
    }

    fn publish(&self, changed: bool) {
        if changed {
            self.deps.library.publish_folder_status();
        }
    }
}
