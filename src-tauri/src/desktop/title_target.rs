use tauri::{AppHandle, Manager};

use crate::constants::window_title::MAIN_WINDOW_LABEL;

/// Where a window title is shown. Abstracts the Tauri handle so the title can be tested
/// without a running app.
pub trait TitleTarget: Send + Sync {
    fn set_title(&self, title: &str) -> Result<(), String>;
}

impl TitleTarget for AppHandle {
    /// The core keeps working with no window (the WebView of spec 009 may be destroyed), so
    /// a missing main window is not an error.
    fn set_title(&self, title: &str) -> Result<(), String> {
        match self.get_webview_window(MAIN_WINDOW_LABEL) {
            Some(window) => window.set_title(title).map_err(|error| error.to_string()),
            None => Ok(()),
        }
    }
}
