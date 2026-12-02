use tauri::{AppHandle, Emitter, State};

use crate::app::AppState;
use crate::constants::events::SETTINGS_CHANGED;
use crate::errors::AppError;
use crate::types::Settings;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, AppError> {
    Ok(state.settings.get())
}

// Task 5 replaces the direct `emit` with the `EventEmitter`.
#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, AppError> {
    let saved = state.settings.update(settings)?;
    app.emit(SETTINGS_CHANGED, &saved)
        .map_err(|error| AppError::Internal(format!("cannot emit {SETTINGS_CHANGED}: {error}")))?;
    Ok(saved)
}
