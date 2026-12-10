use std::sync::Arc;

use tauri::{AppHandle, Manager};

use super::{AppState, LoggerSlot};
use crate::desktop::SuspendInhibitor;

/// The one way Dropify quits (FR-009-9): Ctrl+Q, closing the window when it does not keep
/// playing, and the tray's Quit all go through here.
pub struct AppQuitter {
    handle: AppHandle,
}

impl AppQuitter {
    pub fn new(handle: AppHandle) -> Self {
        Self { handle }
    }

    /// Saves the playing session, then ends the app. The exit cannot be held back by a
    /// window closed to the background, because it carries an exit code.
    pub fn quit(&self) {
        self.save_player();
        self.handle.exit(0);
    }

    /// The last steps on `RunEvent::Exit`: let the computer suspend again, stop the watcher,
    /// save the session and drop the logger guard so the last lines are written.
    pub fn shut_down(&self) {
        self.release_suspend();
        self.stop_watcher();
        self.save_player();
        if let Some(slot) = self.handle.try_state::<LoggerSlot>() {
            slot.release();
        }
    }

    /// The observer threads are not joined on exit, so the inhibition is given back here.
    fn release_suspend(&self) {
        if let Some(inhibitor) = self.handle.try_state::<Arc<SuspendInhibitor>>() {
            inhibitor.shut_down();
        }
    }

    fn stop_watcher(&self) {
        let Some(state) = self.handle.try_state::<AppState>() else {
            return;
        };
        if let Ok(watcher) = state.watcher.service() {
            watcher.shutdown();
        }
    }

    /// Saves the playing session for the next start.
    fn save_player(&self) {
        let Some(state) = self.handle.try_state::<AppState>() else {
            return;
        };
        if let Ok(player) = state.player.service() {
            player.save();
        }
    }
}
