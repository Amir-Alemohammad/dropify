use super::ScanGate;
use crate::types::ScanReport;

/// Marks the gate free when dropped, also if the scan panicked, and wakes the waiters.
pub(super) struct RunningScan<'a> {
    pub gate: &'a ScanGate,
    pub outcome: Option<Result<ScanReport, String>>,
}

impl Drop for RunningScan<'_> {
    fn drop(&mut self) {
        self.gate.finish_scan(self.outcome.take());
    }
}
