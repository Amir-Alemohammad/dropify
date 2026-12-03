use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::library::LibraryService;
use crate::types::{FolderStatus, ScanReport, Track};

#[tauri::command(rename_all = "snake_case")]
pub async fn get_folder_status(state: State<'_, AppState>) -> Result<FolderStatus, AppError> {
    run_blocking(&state, |library| library.folder_status()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn choose_folder(
    state: State<'_, AppState>,
    path: String,
) -> Result<FolderStatus, AppError> {
    run_blocking(&state, move |library| library.choose_folder(&path)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn rescan(state: State<'_, AppState>) -> Result<ScanReport, AppError> {
    run_blocking(&state, |library| library.rescan()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_tracks(state: State<'_, AppState>) -> Result<Vec<Track>, AppError> {
    run_blocking(&state, |library| library.list_tracks()).await
}

/// Runs a library call off the main thread (scans take a while), failing with the stored
/// database error when the library is unavailable.
async fn run_blocking<T, F>(state: &AppState, call: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&LibraryService) -> Result<T, AppError> + Send + 'static,
{
    let library = state.library.service()?.clone();
    tauri::async_runtime::spawn_blocking(move || call(&library))
        .await
        .map_err(|error| AppError::Internal(format!("library task failed: {error}")))?
}
