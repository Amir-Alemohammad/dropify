use std::sync::Arc;

use crate::app::AppState;
use crate::errors::AppError;
use crate::library::LibraryService;
use crate::player::PlayerService;
use crate::playlists::PlaylistService;

/// Runs a library call off the main thread (scans take a while), failing with the stored
/// database error when the library is unavailable.
pub(super) async fn run_blocking<T, F>(state: &AppState, call: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&LibraryService) -> Result<T, AppError> + Send + 'static,
{
    run_on(state.library.service()?.clone(), call).await
}

/// Runs a player call off the main thread (it may look tracks up in the database), failing
/// with the stored database error when the player is unavailable.
pub(super) async fn run_player<T, F>(state: &AppState, call: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&PlayerService) -> Result<T, AppError> + Send + 'static,
{
    run_on(state.player.service()?.clone(), call).await
}

/// Runs a playlist or like call off the main thread, failing with the stored database error
/// when playlists are unavailable.
pub(super) async fn run_playlists<T, F>(state: &AppState, call: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&PlaylistService) -> Result<T, AppError> + Send + 'static,
{
    run_on(state.playlists.service()?.clone(), call).await
}

async fn run_on<S, T, F>(service: Arc<S>, call: F) -> Result<T, AppError>
where
    S: Send + Sync + 'static,
    T: Send + 'static,
    F: FnOnce(&S) -> Result<T, AppError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || call(&service))
        .await
        .map_err(|error| AppError::Internal(format!("background task failed: {error}")))?
}
