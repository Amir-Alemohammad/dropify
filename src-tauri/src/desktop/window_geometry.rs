use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Wry};
use tauri_plugin_window_state::{AppHandleExt, Builder};
use tracing::warn;

use crate::constants::window_state::WINDOW_STATE_FLAGS;

/// Remembers the main window's size, position and maximized state. The plugin restores
/// them on every window it sees created, including the one `WindowLifecycle` builds again,
/// and writes them to disk on exit; `save` writes them earlier, when the window closes, so
/// they survive a shutdown while Dropify plays in the background.
pub struct WindowGeometry {
    handle: AppHandle,
}

impl WindowGeometry {
    pub fn new(handle: AppHandle) -> Self {
        Self { handle }
    }

    /// The plugin that tracks and restores the window state.
    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new().with_state_flags(WINDOW_STATE_FLAGS).build()
    }

    /// Writes the current state of the open windows to disk.
    pub fn save(&self) {
        if let Err(error) = self.handle.save_window_state(WINDOW_STATE_FLAGS) {
            warn!(%error, "cannot save the window size and position");
        }
    }
}
