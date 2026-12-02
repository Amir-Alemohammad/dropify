use std::sync::Mutex;

use super::LoggerGuard;

/// Managed holder of the `LoggerGuard`, so it can be dropped (flushing the last log lines) on exit.
#[derive(Debug)]
pub struct LoggerSlot {
    guard: Mutex<Option<LoggerGuard>>,
}

impl LoggerSlot {
    pub fn new(guard: LoggerGuard) -> Self {
        Self {
            guard: Mutex::new(Some(guard)),
        }
    }

    /// Drops the guard; later calls do nothing.
    pub fn release(&self) {
        if let Ok(mut guard) = self.guard.lock() {
            guard.take();
        }
    }
}
