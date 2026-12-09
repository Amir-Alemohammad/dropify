use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use super::silence_gap_meter::SilenceGapMeter;

/// What the silent test output and the test that drives it share.
#[derive(Debug, Default)]
pub(super) struct NullDeviceState {
    failed: AtomicBool,
    opens: AtomicUsize,
    amplitude: Mutex<f32>,
    gaps: Mutex<SilenceGapMeter>,
}

impl NullDeviceState {
    pub(super) fn record_open(&self) {
        self.opens.fetch_add(1, Ordering::SeqCst);
        self.failed.store(false, Ordering::SeqCst);
    }

    pub(super) fn opens(&self) -> usize {
        self.opens.load(Ordering::SeqCst)
    }

    pub(super) fn fail(&self) {
        self.failed.store(true, Ordering::SeqCst);
    }

    pub(super) fn has_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    pub(super) fn set_amplitude(&self, amplitude: f32) {
        *self
            .amplitude
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = amplitude;
    }

    pub(super) fn amplitude(&self) -> f32 {
        *self
            .amplitude
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn gaps(&self) -> MutexGuard<'_, SilenceGapMeter> {
        self.gaps
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
