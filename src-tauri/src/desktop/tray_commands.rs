use std::sync::Arc;

use tauri::AppHandle;

use super::{TrayPlayback, WindowLifecycle};
use crate::app::AppQuitter;
use crate::types::{PlaybackCommand, TrayAction};

/// Runs what a tray menu item asks for: playback through `TrayPlayback` (off the main
/// thread), the window through `WindowLifecycle` and quitting through `AppQuitter`.
pub struct TrayCommands {
    handle: AppHandle,
    playback: TrayPlayback,
    lifecycle: Arc<WindowLifecycle>,
}

impl TrayCommands {
    pub fn new(handle: AppHandle, playback: TrayPlayback, lifecycle: Arc<WindowLifecycle>) -> Self {
        Self {
            handle,
            playback,
            lifecycle,
        }
    }

    pub fn run(&self, action: TrayAction) {
        match action {
            TrayAction::PlayPause => self.playback.submit(PlaybackCommand::TogglePlay),
            TrayAction::Next => self.playback.submit(PlaybackCommand::Next),
            TrayAction::Show => self.lifecycle.show(),
            TrayAction::Quit => AppQuitter::new(self.handle.clone()).quit(),
        }
    }
}
