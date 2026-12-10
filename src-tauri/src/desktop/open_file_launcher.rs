use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use tauri::{AppHandle, Manager, Wry};
use tracing::warn;

use super::{LaunchPaths, OpenFileHandler, PendingNotice, WindowLifecycle};
use crate::app::AppState;
use crate::constants::open_file::{
    MISSING_FILE_MESSAGE, NOTICE_PENDING_EVENT, OPEN_FAILED_PREFIX, UNSUPPORTED_FILE_MESSAGE,
};
use crate::errors::AppError;
use crate::types::{OpenAction, OpenRefusal};

/// Plays the files a launch asked to open, from a first start or a second launch (FR-010-3),
/// and brings the window forward.
pub struct OpenFileLauncher {
    handle: AppHandle<Wry>,
}

impl OpenFileLauncher {
    pub fn new(handle: AppHandle<Wry>) -> Self {
        Self { handle }
    }

    /// Opens the first audio file among `args` (program name first) and shows the window once.
    /// Returns `false`, doing nothing, when `args` name no file at all.
    pub fn open(&self, args: &[OsString], cwd: &Path) -> bool {
        let paths = LaunchPaths::from_args(args, cwd);
        if paths.is_empty() {
            return false;
        }
        if let Some(lifecycle) = self.handle.try_state::<Arc<WindowLifecycle>>() {
            lifecycle.show();
        }
        let Some(state) = self.handle.try_state::<AppState>() else {
            return true;
        };
        let watched = state.settings.get().watched_folder;
        let tracks = state
            .library
            .service()
            .and_then(|library| library.catalog().all())
            .unwrap_or_default();
        let action = OpenFileHandler::resolve(&paths, Path::new(&watched), &tracks);
        if let Err(message) = Self::perform(&state, action) {
            warn!(%message, "cannot open the requested file");
            self.notify(&state, message);
        }
        true
    }

    /// Does `action`; on failure, the message to show the user.
    fn perform(state: &AppState, action: OpenAction) -> Result<(), String> {
        match action {
            OpenAction::PlayInFolder { context, start } => state
                .player
                .service()
                .and_then(|player| player.play_context(context, start))
                .map(drop)
                .map_err(Self::failure_message),
            OpenAction::PlayExternal { path } => state
                .player
                .service()
                .and_then(|player| player.play_external(&path))
                .map(drop)
                .map_err(Self::failure_message),
            OpenAction::Ignore(refusal) => Err(Self::refusal_message(refusal).to_owned()),
        }
    }

    fn failure_message(error: AppError) -> String {
        format!("{OPEN_FAILED_PREFIX}{error}")
    }

    fn refusal_message(refusal: OpenRefusal) -> &'static str {
        match refusal {
            OpenRefusal::Unsupported => UNSUPPORTED_FILE_MESSAGE,
            OpenRefusal::Missing => MISSING_FILE_MESSAGE,
        }
    }

    /// Leaves `message` for the window to take, and tells a window that is already listening.
    fn notify(&self, state: &AppState, message: String) {
        if let Some(notice) = self.handle.try_state::<Arc<PendingNotice>>() {
            notice.set(message);
            state.events.emit(NOTICE_PENDING_EVENT, &());
        }
    }
}
