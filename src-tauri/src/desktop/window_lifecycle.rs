use std::sync::Arc;

use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};
use tracing::warn;

use super::{ClosePolicy, CoreEventHub, HideState};
use crate::constants::window_title::MAIN_WINDOW_LABEL;
use crate::types::{CloseAction, CoreEvent};
use crate::watcher::WindowFocus;

/// Owns the main window's existence: closing it to the background (its WebView is
/// destroyed, P4), and showing or re-creating it. The window is always looked up by label,
/// so no handle to a destroyed window is kept.
pub struct WindowLifecycle {
    handle: AppHandle,
    events: Arc<CoreEventHub>,
    hidden: HideState,
}

impl WindowLifecycle {
    pub fn new(handle: AppHandle, events: Arc<CoreEventHub>) -> Self {
        Self {
            handle,
            events,
            hidden: HideState::new(),
        }
    }

    /// The main window is being closed. On `Hide` the close goes on and the app keeps
    /// running without a window; on `Quit` the caller quits.
    pub fn close_requested(&self, playing: bool, keep_playing_when_closed: bool) -> CloseAction {
        let action = ClosePolicy::decide(playing, keep_playing_when_closed);
        if action == CloseAction::Hide {
            self.hidden.hide();
        }
        action
    }

    /// Whether an exit request must be held back so the core keeps playing.
    pub fn prevents_exit(&self, code: Option<i32>) -> bool {
        self.hidden.prevents_exit(code)
    }

    /// Brings the main window to the front, creating it again if it was closed to the
    /// background. Safe from any thread: the work runs on the main thread.
    pub fn show(&self) {
        self.hidden.clear();
        let handle = self.handle.clone();
        let events = self.events.clone();
        let queued = self
            .handle
            .run_on_main_thread(move || Self::show_on_main_thread(&handle, &events));
        if let Err(error) = queued {
            warn!(%error, "cannot show the main window");
        }
    }

    /// Whether the main window exists and is shown.
    pub fn is_visible(&self) -> bool {
        self.main_window()
            .is_some_and(|window| window.is_visible().unwrap_or(false))
    }

    fn main_window(&self) -> Option<WebviewWindow> {
        self.handle.get_webview_window(MAIN_WINDOW_LABEL)
    }

    fn show_on_main_thread(handle: &AppHandle, events: &CoreEventHub) {
        match handle.get_webview_window(MAIN_WINDOW_LABEL) {
            Some(window) => Self::bring_forward(&window),
            None => Self::recreate(handle, events),
        }
    }

    fn bring_forward(window: &WebviewWindow) {
        let shown = window
            .unminimize()
            .and_then(|()| window.show())
            .and_then(|()| window.set_focus());
        if let Err(error) = shown {
            warn!(%error, "cannot bring the main window forward");
        }
    }

    /// Builds the window from its `tauri.conf.json` entry, so dev and release URLs both work.
    /// `WindowGeometry`'s plugin then gives it back its last size, position and maximized state.
    fn recreate(handle: &AppHandle, events: &CoreEventHub) {
        let config = handle
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == MAIN_WINDOW_LABEL)
            .cloned();
        let Some(config) = config else {
            warn!("no main window in the app config");
            return;
        };
        match WebviewWindowBuilder::from_config(handle, &config).and_then(|builder| builder.build())
        {
            Ok(window) => {
                if let Err(error) = window.set_focus() {
                    warn!(%error, "cannot focus the new main window");
                }
                events.publish(CoreEvent::WindowCreated);
            }
            Err(error) => warn!(%error, "cannot create the main window again"),
        }
    }
}

impl WindowFocus for WindowLifecycle {
    /// A missing or destroyed window (closed to the background) counts as not focused, so new
    /// downloads are still notified. Only a failure to read an existing window's state counts as
    /// focused, so that nothing is notified about a window the user may be looking at.
    fn is_focused(&self) -> bool {
        match self.main_window() {
            Some(window) => window.is_focused().unwrap_or(true),
            None => false,
        }
    }
}
