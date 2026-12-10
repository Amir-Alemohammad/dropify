use std::path::Path;
use std::sync::Arc;

use tauri::{AppHandle, Manager, Wry};
use tracing::{info, warn};

use super::{LaunchPaths, OpenFileHandler, WindowLifecycle};
use crate::app::AppState;
use crate::constants::events::PLAYER_ERROR;
use crate::constants::file_manager::OPEN_REFUSED_MESSAGE;
use crate::errors::AppError;
use crate::types::{OpenAction, PlayerError};

/// Plays the files a launch asked to open, from a first start or a second launch (FR-010-3),
/// and brings the window forward.
pub struct OpenFileLauncher {
    handle: AppHandle<Wry>,
}

impl OpenFileLauncher {
    pub fn new(handle: AppHandle<Wry>) -> Self {
        Self { handle }
    }

    /// Opens the first audio file among `args` (program name first). Does nothing when `args`
    /// name no file at all.
    pub fn open(&self, args: &[String], cwd: &Path) {
        let paths = LaunchPaths::from_args(args, cwd);
        if paths.is_empty() {
            return;
        }
        if let Some(lifecycle) = self.handle.try_state::<Arc<WindowLifecycle>>() {
            lifecycle.show();
        }
        let Some(state) = self.handle.try_state::<AppState>() else {
            return;
        };
        let watched = state.settings.get().watched_folder;
        let tracks = state
            .library
            .service()
            .and_then(|library| library.catalog().all())
            .unwrap_or_default();
        let action = OpenFileHandler::resolve(&paths, Path::new(&watched), &tracks);
        if let Err(error) = Self::perform(&state, action) {
            warn!(%error, "cannot open the requested file");
        }
    }

    fn perform(state: &AppState, action: OpenAction) -> Result<(), AppError> {
        match action {
            OpenAction::PlayInFolder { context, start } => {
                state.player.service()?.play_context(context, start)?;
            }
            OpenAction::PlayExternal { path } => {
                state.player.service()?.play_external(&path)?;
            }
            OpenAction::Ignore => {
                info!("nothing to open: no supported audio file was given");
                state.events.emit(
                    PLAYER_ERROR,
                    &PlayerError {
                        track_id: None,
                        message: OPEN_REFUSED_MESSAGE.to_owned(),
                    },
                );
            }
        }
        Ok(())
    }
}
