use tauri::State;

use crate::app::AppState;
use crate::constants::events::SETTINGS_CHANGED;
use crate::errors::AppError;
use crate::types::Settings;

#[tauri::command(rename_all = "snake_case")]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, AppError> {
    Ok(state.settings.get())
}

/// Saves every setting except the watched folder, which `choose_folder` changes.
#[tauri::command(rename_all = "snake_case")]
pub fn update_settings(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, AppError> {
    let saved = state.settings.update_same_folder(settings)?;
    state.events.emit(SETTINGS_CHANGED, &saved);
    Ok(saved)
}
