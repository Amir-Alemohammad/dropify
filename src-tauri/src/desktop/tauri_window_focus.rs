use tauri::{AppHandle, Manager};

use crate::constants::window_title::MAIN_WINDOW_LABEL;
use crate::watcher::WindowFocus;

/// Reads the main window's focus through Tauri.
pub struct TauriWindowFocus {
    handle: AppHandle,
}

impl TauriWindowFocus {
    pub fn new(handle: AppHandle) -> Self {
        Self { handle }
    }
}

impl WindowFocus for TauriWindowFocus {
    /// Counts as focused when the window or its state cannot be read, so that nothing is
    /// notified about a window the user may be looking at.
    fn is_focused(&self) -> bool {
        self.handle
            .get_webview_window(MAIN_WINDOW_LABEL)
            .and_then(|window| window.is_focused().ok())
            .unwrap_or(true)
    }
}
