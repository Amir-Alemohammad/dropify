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
    /// A missing or destroyed window (closed to the tray) counts as not focused, so new
    /// downloads are still notified. Only a failure to read an existing window's state counts as
    /// focused, so that nothing is notified about a window the user may be looking at.
    fn is_focused(&self) -> bool {
        match self.handle.get_webview_window(MAIN_WINDOW_LABEL) {
            Some(window) => window.is_focused().unwrap_or(true),
            None => false,
        }
    }
}
