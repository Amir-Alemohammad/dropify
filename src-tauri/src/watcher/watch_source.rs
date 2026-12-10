use std::time::Instant;

use super::{FolderPoller, NativeWatch};

/// How the folder is being followed right now.
pub enum WatchSource {
    /// OS events.
    #[allow(dead_code)] // held only to keep the OS watch alive
    Native(NativeWatch),
    /// The OS watch is unavailable; the folder is compared on a timer.
    Polling(FolderPoller),
    /// The folder is gone; the watch is tried again at the given time.
    Missing { retry_at: Instant },
}
