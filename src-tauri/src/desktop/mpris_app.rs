use std::sync::Arc;

use tauri::{AppHandle, Manager};

use super::WindowLifecycle;
use crate::app::AppQuitter;

/// The app-level MPRIS calls: Raise and Quit.
pub trait MprisApp: Send + Sync {
    fn raise(&self);
    fn quit(&self);
}

impl MprisApp for AppHandle {
    /// Shows the main window, creating it again when it was closed to the background.
    fn raise(&self) {
        if let Some(lifecycle) = self.try_state::<Arc<WindowLifecycle>>() {
            lifecycle.show();
        }
    }

    /// The one quit path: saves the session, then exits.
    fn quit(&self) {
        AppQuitter::new(self.clone()).quit();
    }
}
