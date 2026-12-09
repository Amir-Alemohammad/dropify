use crate::constants::limits::MAX_CONSECUTIVE_FAILURES;

/// Counts tracks that failed to play in a row; playback stops at the limit (FR-005-12).
#[derive(Debug, Default)]
pub(super) struct FailureCounter {
    in_a_row: u32,
}

impl FailureCounter {
    /// Counts one more failure. True when that makes too many in a row.
    pub(super) fn fail(&mut self) -> bool {
        self.in_a_row += 1;
        self.in_a_row >= MAX_CONSECUTIVE_FAILURES
    }

    /// A track played, or the owner chose one: the run of failures is over.
    pub(super) fn reset(&mut self) {
        self.in_a_row = 0;
    }
}
