use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use super::silence_gap_meter::SilenceGapMeter;

/// What the silent test output and the test that drives it share.
#[derive(Debug, Default)]
pub struct NullDeviceState {
    failed: AtomicBool,
    refusing: AtomicBool,
    open: AtomicBool,
    opens: AtomicUsize,
    queued: AtomicUsize,
    amplitude: Mutex<f32>,
    gaps: Mutex<SilenceGapMeter>,
}

impl NullDeviceState {
    pub fn record_open(&self) {
        self.opens.fetch_add(1, Ordering::SeqCst);
        self.open.store(true, Ordering::SeqCst);
        self.failed.store(false, Ordering::SeqCst);
    }

    pub fn record_close(&self) {
        self.open.store(false, Ordering::SeqCst);
        self.queued.store(0, Ordering::SeqCst);
    }

    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }

    pub fn opens(&self) -> usize {
        self.opens.load(Ordering::SeqCst)
    }

    pub fn set_refusing(&self, refusing: bool) {
        self.refusing.store(refusing, Ordering::SeqCst);
    }

    pub fn is_refusing(&self) -> bool {
        self.refusing.load(Ordering::SeqCst)
    }

    pub fn fail(&self) {
        self.failed.store(true, Ordering::SeqCst);
    }

    pub fn has_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    pub fn set_queued(&self, queued: usize) {
        self.queued.store(queued, Ordering::SeqCst);
    }

    pub fn queued(&self) -> usize {
        self.queued.load(Ordering::SeqCst)
    }

    pub fn set_amplitude(&self, amplitude: f32) {
        *Self::locked(&self.amplitude) = amplitude;
    }

    pub fn amplitude(&self) -> f32 {
        *Self::locked(&self.amplitude)
    }

    pub fn gaps(&self) -> MutexGuard<'_, SilenceGapMeter> {
        Self::locked(&self.gaps)
    }

    fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
