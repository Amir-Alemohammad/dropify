use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex, PoisonError};

use crate::types::Settings;

/// A function told about every saved settings value.
pub type SettingsListener = Arc<dyn Fn(&Settings) + Send + Sync>;

/// The in-process subscribers of a `SettingsStore` (R110).
#[derive(Default)]
pub struct SettingsListeners {
    listeners: Mutex<Vec<SettingsListener>>,
}

impl SettingsListeners {
    pub fn add(&self, listener: SettingsListener) {
        self.lock().push(listener);
    }

    /// Calls every listener with `settings`. The list is copied first, so a listener may
    /// subscribe or read the store; a panicking listener is logged and does not stop the rest.
    pub fn notify(&self, settings: &Settings) {
        let listeners = self.lock().clone();
        for listener in listeners {
            if catch_unwind(AssertUnwindSafe(|| listener(settings))).is_err() {
                tracing::warn!("a settings listener panicked");
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<SettingsListener>> {
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for SettingsListeners {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SettingsListeners")
    }
}
