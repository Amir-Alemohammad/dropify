use std::path::PathBuf;

use tauri::State;

use super::run_blocking::run_blocking;
use crate::app::AppState;
use crate::desktop::FileManager;
use crate::errors::AppError;
use crate::types::{FolderStatus, ScanReport, Track, TrackId};

#[tauri::command(rename_all = "snake_case")]
pub async fn get_folder_status(state: State<'_, AppState>) -> Result<FolderStatus, AppError> {
    run_blocking(&state, |library| library.folder_status()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn choose_folder(
    state: State<'_, AppState>,
    path: String,
) -> Result<FolderStatus, AppError> {
    let folder = PathBuf::from(&path);
    let status = run_blocking(&state, move |library| library.choose_folder(&path)).await?;
    let watcher = state.watcher.service()?.clone();
    // Stopping the old watcher waits for its thread, so keep it off the async runtime.
    tauri::async_runtime::spawn_blocking(move || watcher.restart(folder))
        .await
        .map_err(|error| AppError::Internal(format!("background task failed: {error}")))?;
    Ok(status)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn rescan(state: State<'_, AppState>) -> Result<ScanReport, AppError> {
    run_blocking(&state, |library| library.rescan()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_tracks(state: State<'_, AppState>) -> Result<Vec<Track>, AppError> {
    run_blocking(&state, |library| library.list_tracks()).await
}

/// Opens the file manager with the track's file selected. The path is resolved here from
/// the id; the UI never passes one (FR-006-6).
#[tauri::command(rename_all = "snake_case")]
pub async fn show_in_folder(state: State<'_, AppState>, id: TrackId) -> Result<(), AppError> {
    run_blocking(&state, move |library| {
        let details = library.track_details(id)?;
        FileManager::system().show(std::path::Path::new(&details.abs_path))
    })
    .await
}
