use std::time::Instant;

use super::{FolderPoller, NativeWatch};

/// How the folder is being followed right now.
pub enum WatchSource {
    /// OS events.
    #[allow(dead_code)] // held only to keep the OS watch alive
    Native(NativeWatch),
    /// The OS watch is unavailable; the folder is compared on a timer. The OS watch is tried
    /// again at `retry_at`; `None` keeps polling for good (tests).
    Polling {
        poller: FolderPoller,
        retry_at: Option<Instant>,
    },
    /// The folder is gone (or cannot be read); the watch is tried again at the given time.
    Missing { retry_at: Instant },
}
