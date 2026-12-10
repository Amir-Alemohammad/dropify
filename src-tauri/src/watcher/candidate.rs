/// Settle state of one file the watcher has seen.
#[derive(Debug)]
pub(super) struct Candidate {
    pub last_size: Option<u64>,
    /// Clock reading when the size last changed or the file was last written.
    pub stable_since: u64,
    pub first_seen: u64,
    /// A write arrived and no close has followed it yet.
    pub open_for_write: bool,
    /// Seen by polling only: no events, so no close is ever expected.
    pub polled: bool,
}

impl Candidate {
    pub fn new(now: u64, polled: bool) -> Self {
        Self {
            last_size: None,
            stable_since: now,
            first_seen: now,
            open_for_write: false,
            polled,
        }
    }
}
