use tauri::State;

use super::run_blocking::run_playlists;
use crate::app::AppState;
use crate::errors::AppError;
use crate::types::{AddResult, Playlist, Track, TrackId};

#[tauri::command(rename_all = "snake_case")]
pub async fn toggle_like(state: State<'_, AppState>, id: TrackId) -> Result<Track, AppError> {
    run_playlists(&state, move |playlists| playlists.toggle_like(id)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_playlists(state: State<'_, AppState>) -> Result<Vec<Playlist>, AppError> {
    run_playlists(&state, |playlists| playlists.list()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn create_playlist(
    state: State<'_, AppState>,
    name: String,
) -> Result<Playlist, AppError> {
    run_playlists(&state, move |playlists| playlists.create(&name)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn rename_playlist(
    state: State<'_, AppState>,
    id: i64,
    name: String,
) -> Result<Playlist, AppError> {
    run_playlists(&state, move |playlists| playlists.rename(id, &name)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn delete_playlist(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    run_playlists(&state, move |playlists| playlists.delete(id)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn add_to_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    ids: Vec<TrackId>,
    allow_duplicates: bool,
) -> Result<AddResult, AppError> {
    run_playlists(&state, move |playlists| {
        playlists.add(playlist_id, &ids, allow_duplicates)
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn remove_from_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    index: u32,
) -> Result<Playlist, AppError> {
    run_playlists(&state, move |playlists| {
        playlists.remove(playlist_id, index)
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn move_in_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    from: u32,
    to: u32,
) -> Result<Playlist, AppError> {
    run_playlists(&state, move |playlists| {
        playlists.move_item(playlist_id, from, to)
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn move_playlist(
    state: State<'_, AppState>,
    from: u32,
    to: u32,
) -> Result<Playlist, AppError> {
    run_playlists(&state, move |playlists| playlists.move_playlist(from, to)).await
}
