use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use crate::errors::AppError;
use crate::types::ScanReport;

#[derive(Default)]
struct GateState {
    running: bool,
    /// The running work is an exclusive one (an edit), which scans cannot join.
    exclusive: bool,
    waiting: usize,
    finished_runs: u64,
    last: Option<Result<ScanReport, String>>,
}

/// Lets one scan, or one exclusive edit, run at a time. The scan itself runs outside the gate's lock, so nothing
/// else (such as listing tracks) ever waits for it.
#[derive(Default)]
pub struct ScanGate {
    state: Mutex<GateState>,
    changed: Condvar,
}

impl ScanGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// Requests currently blocked behind a running scan.
    pub fn waiting(&self) -> usize {
        self.lock().waiting
    }

    /// Runs `scan`, unless one is already running: then waits for it and returns its report
    /// (a rescan request during a scan is answered by that scan). Behind an exclusive edit it
    /// waits for the edit, then scans.
    pub fn run_or_join(
        &self,
        scan: impl FnOnce() -> Result<ScanReport, AppError>,
    ) -> Result<ScanReport, AppError> {
        let state = self.lock();
        if state.running && !state.exclusive {
            return self.join(state);
        }
        let state = self.await_idle(state);
        self.lead(state, scan)
    }

    /// Waits for any running scan to finish, then runs `scan` (it needs its own result).
    pub fn run_after_current(
        &self,
        scan: impl FnOnce() -> Result<ScanReport, AppError>,
    ) -> Result<ScanReport, AppError> {
        let state = self.await_idle(self.lock());
        self.lead(state, scan)
    }

    /// Waits for any running work, then runs `work` with no scan running beside it.
    pub fn run_exclusive<T>(
        &self,
        work: impl FnOnce() -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mut state = self.await_idle(self.lock());
        state.running = true;
        state.exclusive = true;
        drop(state);
        let _release = ExclusiveRun { gate: self };
        work()
    }

    /// Blocks until nothing runs; counts as waiting only while it blocks.
    fn await_idle<'a>(&self, mut state: MutexGuard<'a, GateState>) -> MutexGuard<'a, GateState> {
        state.waiting += 1;
        while state.running {
            state = self.wait(state);
        }
        state.waiting -= 1;
        state
    }

    fn join(&self, mut state: MutexGuard<'_, GateState>) -> Result<ScanReport, AppError> {
        let joined_run = state.finished_runs;
        state.waiting += 1;
        while state.finished_runs == joined_run {
            state = self.wait(state);
        }
        state.waiting -= 1;
        match state.last.clone() {
            Some(Ok(report)) => Ok(report),
            Some(Err(message)) => Err(AppError::Internal(format!(
                "the running scan failed: {message}"
            ))),
            None => Err(AppError::Internal(
                "the running scan was aborted".to_owned(),
            )),
        }
    }

    fn lead(
        &self,
        mut state: MutexGuard<'_, GateState>,
        scan: impl FnOnce() -> Result<ScanReport, AppError>,
    ) -> Result<ScanReport, AppError> {
        state.running = true;
        drop(state);
        let mut run = RunningScan {
            gate: self,
            outcome: None,
        };
        let result = scan();
        run.outcome = Some(
            result
                .as_ref()
                .map(Clone::clone)
                .map_err(ToString::to_string),
        );
        result
    }

    fn wait<'a>(&self, state: MutexGuard<'a, GateState>) -> MutexGuard<'a, GateState> {
        self.changed
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Marks the gate free when dropped, also if the scan panicked, and wakes the waiters.
struct RunningScan<'a> {
    gate: &'a ScanGate,
    outcome: Option<Result<ScanReport, String>>,
}

impl Drop for RunningScan<'_> {
    fn drop(&mut self) {
        let mut state = self.gate.lock();
        state.running = false;
        state.finished_runs += 1;
        state.last = self.outcome.take();
        self.gate.changed.notify_all();
    }
}

/// Frees the gate when an exclusive edit ends, also if it panicked, and wakes the waiters.
struct ExclusiveRun<'a> {
    gate: &'a ScanGate,
}

impl Drop for ExclusiveRun<'_> {
    fn drop(&mut self) {
        let mut state = self.gate.lock();
        state.running = false;
        state.exclusive = false;
        self.gate.changed.notify_all();
    }
}
