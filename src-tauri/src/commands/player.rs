use tauri::State;

use super::run_blocking::run_player;
use crate::app::AppState;
use crate::errors::AppError;
use crate::types::{PlayContext, PlayerState, QueueSnapshot, TrackId};

#[tauri::command(rename_all = "snake_case")]
pub async fn play_context(
    state: State<'_, AppState>,
    context: PlayContext,
    start: TrackId,
) -> Result<PlayerState, AppError> {
    run_player(&state, move |player| player.play_context(context, start)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn toggle_play(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.toggle_play()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn toggle_play_in_context(
    state: State<'_, AppState>,
    context: PlayContext,
) -> Result<PlayerState, AppError> {
    run_player(&state, move |player| player.toggle_play_in_context(context)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn play(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.play()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn pause(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.pause()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn next(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.next()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn previous(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.previous()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn seek(state: State<'_, AppState>, position_ms: u64) -> Result<PlayerState, AppError> {
    run_player(&state, move |player| player.seek(position_ms)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn set_volume(state: State<'_, AppState>, volume: u8) -> Result<PlayerState, AppError> {
    run_player(&state, move |player| player.set_volume(volume)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn toggle_mute(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.toggle_mute()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn set_shuffle(
    state: State<'_, AppState>,
    shuffle: bool,
) -> Result<PlayerState, AppError> {
    run_player(&state, move |player| player.set_shuffle(shuffle)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn cycle_repeat(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.cycle_repeat()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn play_next(
    state: State<'_, AppState>,
    ids: Vec<TrackId>,
) -> Result<QueueSnapshot, AppError> {
    run_player(&state, move |player| player.play_next(ids)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn enqueue(
    state: State<'_, AppState>,
    ids: Vec<TrackId>,
) -> Result<QueueSnapshot, AppError> {
    run_player(&state, move |player| player.enqueue(ids)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn remove_up_next(
    state: State<'_, AppState>,
    index: usize,
) -> Result<QueueSnapshot, AppError> {
    run_player(&state, move |player| player.remove_up_next(index)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn move_up_next(
    state: State<'_, AppState>,
    from: usize,
    to: usize,
) -> Result<QueueSnapshot, AppError> {
    run_player(&state, move |player| player.move_up_next(from, to)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn clear_up_next(state: State<'_, AppState>) -> Result<QueueSnapshot, AppError> {
    run_player(&state, |player| player.clear_up_next()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn jump_to(state: State<'_, AppState>, index: usize) -> Result<QueueSnapshot, AppError> {
    run_player(&state, move |player| player.jump_to(index)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_player_state(state: State<'_, AppState>) -> Result<PlayerState, AppError> {
    run_player(&state, |player| player.get_player_state()).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_queue(state: State<'_, AppState>) -> Result<QueueSnapshot, AppError> {
    run_player(&state, |player| player.get_queue()).await
}
