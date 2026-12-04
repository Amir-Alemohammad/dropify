use crate::types::ScanReport;

/// What [`super::ScanGate`] guards: whether work runs, who waits, and the last scan's outcome.
#[derive(Default)]
pub(super) struct GateState {
    pub running: bool,
    /// The running work is an exclusive one (an edit), which scans cannot join.
    pub exclusive: bool,
    pub waiting: usize,
    pub finished_runs: u64,
    pub last: Option<Result<ScanReport, String>>,
}
