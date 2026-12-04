use super::ScanGate;

/// Frees the gate when an exclusive edit ends, also if it panicked, and wakes the waiters.
pub(super) struct ExclusiveRun<'a> {
    pub gate: &'a ScanGate,
}

impl Drop for ExclusiveRun<'_> {
    fn drop(&mut self) {
        self.gate.finish_exclusive();
    }
}
