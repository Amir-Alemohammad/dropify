use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::app::{AppQuitter, AppState};
use crate::desktop::PendingNotice;
use crate::errors::AppError;
use crate::types::AppLocations;

/// Returns the application version baked in at build time.
#[tauri::command(rename_all = "snake_case")]
pub fn app_version() -> Result<String, AppError> {
    Ok(env!("CARGO_PKG_VERSION").to_owned())
}

/// The config, data and cache folders, for the settings screen's About section.
#[tauri::command(rename_all = "snake_case")]
pub fn app_paths(state: State<'_, AppState>) -> Result<AppLocations, AppError> {
    Ok(AppLocations::from(&state.paths))
}

/// The message waiting for the window (a refused or failed open from the file manager), once.
#[tauri::command(rename_all = "snake_case")]
pub fn take_pending_notice(notice: State<'_, Arc<PendingNotice>>) -> Option<String> {
    notice.take()
}

/// Saves the session and quits (Ctrl+Q, FR-009-9).
#[tauri::command(rename_all = "snake_case")]
pub fn quit_app(app: AppHandle) -> Result<(), AppError> {
    AppQuitter::new(app).quit();
    Ok(())
}
