use std::sync::Arc;

use super::{DecodeProbe, NewTracksSink, PendingDownloads, WatchHealth, WatchStarter};
use crate::library::{LibraryService, TickClock};
use crate::types::{ScanLimits, WatchTiming};

/// What a folder watcher works with. The fields are public so tests can shorten the timing and
/// swap the clock, the probe and the sink.
#[derive(Clone)]
pub struct WatcherDeps {
    pub library: Arc<LibraryService>,
    pub sink: Arc<dyn NewTracksSink>,
    /// Shared with the library, which reports it in the folder status.
    pub health: WatchHealth,
    /// Shared with the scanner, which skips these downloads.
    pub pending: PendingDownloads,
    pub clock: Arc<dyn TickClock>,
    pub probe: Arc<dyn DecodeProbe>,
    pub starter: Arc<dyn WatchStarter>,
    pub timing: WatchTiming,
    pub limits: ScanLimits,
}

impl WatcherDeps {
    /// Real clock and probe and the default timing; `sink` gets the tracks the watcher adds.
    pub fn production(
        library: Arc<LibraryService>,
        sink: Arc<dyn NewTracksSink>,
        pending: PendingDownloads,
        health: WatchHealth,
        limits: ScanLimits,
    ) -> Self {
        Self {
            library,
            sink,
            health,
            pending,
            clock: Arc::new(crate::library::SystemTickClock::new()),
            probe: Arc::new(super::PlayableProbe),
            starter: Arc::new(super::NotifyWatchStarter),
            timing: WatchTiming::default(),
            limits,
        }
    }
}
