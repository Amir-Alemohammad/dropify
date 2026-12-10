use std::fmt;
use std::sync::{Mutex, PoisonError};

use crate::types::Settings;

/// A function told about every saved settings value.
pub type SettingsListener = Box<dyn Fn(&Settings) + Send + Sync>;

/// The in-process subscribers of a `SettingsStore` (R110).
#[derive(Default)]
pub struct SettingsListeners {
    listeners: Mutex<Vec<SettingsListener>>,
}

impl SettingsListeners {
    pub fn add(&self, listener: SettingsListener) {
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(listener);
    }

    pub fn notify(&self, settings: &Settings) {
        let listeners = self
            .listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for listener in listeners.iter() {
            listener(settings);
        }
    }
}

impl fmt::Debug for SettingsListeners {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SettingsListeners")
    }
}
