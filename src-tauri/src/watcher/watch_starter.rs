use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::Duration;

use super::watch_message::WatchMessage;
use super::{NativeWatch, WatchFailure};

/// Starts the OS watch. A seam: tests wrap the real one to reach the channel the watch reports
/// into, so they can deliver errors as if the OS had.
pub trait WatchStarter: Send + Sync {
    fn start(
        &self,
        folder: &Path,
        debounce: Duration,
        events: Sender<WatchMessage>,
    ) -> Result<NativeWatch, WatchFailure>;
}

/// The real thing.
pub struct NotifyWatchStarter;

impl WatchStarter for NotifyWatchStarter {
    fn start(
        &self,
        folder: &Path,
        debounce: Duration,
        events: Sender<WatchMessage>,
    ) -> Result<NativeWatch, WatchFailure> {
        NativeWatch::start(folder, debounce, events)
    }
}
