use tauri::State;

use super::run_blocking::run_blocking;
use crate::app::AppState;
use crate::errors::AppError;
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
