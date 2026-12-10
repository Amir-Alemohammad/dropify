/// Settle state of one file the watcher has seen.
#[derive(Debug)]
pub(super) struct Candidate {
    pub last_size: Option<u64>,
    /// Clock reading of the last activity: a write event or a size change. The stability
    /// window and the give-up timeout both count from here.
    pub last_activity: u64,
    /// `last_activity` at the time the decode probe last failed; the file is not probed again
    /// until something changes it.
    pub failed_probe_at: Option<u64>,
    /// A write arrived and no close has followed it yet.
    pub open_for_write: bool,
    /// Seen by polling only: no events, so no close is ever expected.
    pub polled: bool,
}

impl Candidate {
    pub fn new(now: u64, polled: bool, size: Option<u64>) -> Self {
        Self {
            last_size: size,
            last_activity: now,
            failed_probe_at: None,
            open_for_write: false,
            polled,
        }
    }
}
