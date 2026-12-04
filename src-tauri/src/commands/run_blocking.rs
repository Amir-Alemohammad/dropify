use crate::app::AppState;
use crate::errors::AppError;
use crate::library::LibraryService;

/// Runs a library call off the main thread (scans take a while), failing with the stored
/// database error when the library is unavailable.
pub(super) async fn run_blocking<T, F>(state: &AppState, call: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&LibraryService) -> Result<T, AppError> + Send + 'static,
{
    let library = state.library.service()?.clone();
    tauri::async_runtime::spawn_blocking(move || call(&library))
        .await
        .map_err(|error| AppError::Internal(format!("library task failed: {error}")))?
}
