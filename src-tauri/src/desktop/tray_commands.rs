use std::sync::Arc;

use tauri::AppHandle;
use tracing::warn;

use super::WindowLifecycle;
use crate::app::{AppQuitter, ServiceHandle};
use crate::errors::AppError;
use crate::player::PlayerService;
use crate::types::{PlayerState, TrayAction};

/// Runs what a tray menu item asks for: playback through the player service, the window
/// through `WindowLifecycle` and quitting through `AppQuitter`.
pub struct TrayCommands {
    handle: AppHandle,
    player: ServiceHandle<PlayerService>,
    lifecycle: Arc<WindowLifecycle>,
}

impl TrayCommands {
    pub fn new(
        handle: AppHandle,
        player: ServiceHandle<PlayerService>,
        lifecycle: Arc<WindowLifecycle>,
    ) -> Self {
        Self {
            handle,
            player,
            lifecycle,
        }
    }

    pub fn run(&self, action: TrayAction) {
        match action {
            TrayAction::PlayPause => self.playback(PlayerService::toggle_play),
            TrayAction::Next => self.playback(PlayerService::next),
            TrayAction::Show => self.lifecycle.show(),
            TrayAction::Quit => AppQuitter::new(self.handle.clone()).quit(),
        }
    }

    fn playback(&self, call: fn(&PlayerService) -> Result<PlayerState, AppError>) {
        let result = self.player.service().and_then(|player| call(player));
        if let Err(error) = result {
            warn!(%error, "the tray cannot control the player");
        }
    }
}
