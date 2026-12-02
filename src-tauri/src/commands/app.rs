use crate::errors::AppError;

/// Returns the application version baked in at build time.
#[tauri::command]
pub fn app_version() -> Result<String, AppError> {
    Ok(env!("CARGO_PKG_VERSION").to_owned())
}
