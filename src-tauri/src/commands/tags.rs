use tauri::State;

use super::run_blocking::run_blocking;
use crate::app::AppState;
use crate::errors::AppError;
use crate::types::{TagEdit, Track, TrackDetails, TrackId};

#[tauri::command(rename_all = "snake_case")]
pub async fn get_track_details(
    state: State<'_, AppState>,
    id: TrackId,
) -> Result<TrackDetails, AppError> {
    run_blocking(&state, move |library| library.track_details(id)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn save_tag_edit(state: State<'_, AppState>, edit: TagEdit) -> Result<Track, AppError> {
    run_blocking(&state, move |library| library.save_tag_edit(edit)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn reset_tag_edit(state: State<'_, AppState>, id: TrackId) -> Result<Track, AppError> {
    run_blocking(&state, move |library| library.reset_tag_edit(id)).await
}
