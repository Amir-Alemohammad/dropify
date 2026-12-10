use std::time::Duration;

use crate::constants::timing::{
    POLL_FALLBACK_INTERVAL, SETTLE_GIVE_UP_AFTER, SETTLE_STABLE_FOR, WATCH_DEBOUNCE, WATCH_TICK,
};

/// The durations the folder watcher runs on; tests shorten them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatchTiming {
    /// A download must keep its size this long before it is listed.
    pub stable_for: Duration,
    /// A download with no activity this long is given up on.
    pub give_up_after: Duration,
    /// How often downloads and the folder are checked.
    pub tick: Duration,
    /// How often the folder is compared when the OS watcher is unavailable, and how often a
    /// missing folder is looked for.
    pub poll_interval: Duration,
    /// Events closer together than this are merged.
    pub debounce: Duration,
}

impl Default for WatchTiming {
    fn default() -> Self {
        Self {
            stable_for: SETTLE_STABLE_FOR,
            give_up_after: SETTLE_GIVE_UP_AFTER,
            tick: WATCH_TICK,
            poll_interval: POLL_FALLBACK_INTERVAL,
            debounce: WATCH_DEBOUNCE,
        }
    }
}
