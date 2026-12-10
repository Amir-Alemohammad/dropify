use tauri::State;

use crate::app::AppState;
use crate::constants::events::SETTINGS_CHANGED;
use crate::errors::AppError;
use crate::types::{Settings, SettingsPatch, UiPrefs};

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

/// Saves the UI preferences (last view, sort and scroll per view) and nothing else.
#[tauri::command(rename_all = "snake_case")]
pub fn update_ui_prefs(state: State<'_, AppState>, ui: UiPrefs) -> Result<Settings, AppError> {
    let saved = state.settings.update_ui(ui)?;
    state.events.emit(SETTINGS_CHANGED, &saved);
    Ok(saved)
}

/// Applies a change to the toggles and theme on top of the latest settings (no lost updates).
#[tauri::command(rename_all = "snake_case")]
pub fn update_settings_patch(
    state: State<'_, AppState>,
    patch: SettingsPatch,
) -> Result<Settings, AppError> {
    let saved = state.settings.update_patch(&patch)?;
    state.events.emit(SETTINGS_CHANGED, &saved);
    Ok(saved)
}
