use std::sync::{Arc, Mutex};

use crate::errors::AppError;

/// Where a `TrackDecoder` records the error that ended its stream early. The source moves into
/// rodio, so the engine keeps a clone of this slot to read the error afterwards.
#[derive(Clone, Default)]
pub struct DecodeFailureSlot {
    error: Arc<Mutex<Option<AppError>>>,
}

impl DecodeFailureSlot {
    pub(super) fn record(&self, error: AppError) {
        *self.lock() = Some(error);
    }

    pub(super) fn clear(&self) {
        self.lock().take();
    }

    /// Takes the recorded error, leaving the slot empty.
    pub fn take(&self) -> Option<AppError> {
        self.lock().take()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<AppError>> {
        self.error.lock().unwrap_or_else(|p| p.into_inner())
    }
}
