use crate::errors::AppError;

/// Returns the application version baked in at build time.
#[tauri::command(rename_all = "snake_case")]
pub fn app_version() -> Result<String, AppError> {
    Ok(env!("CARGO_PKG_VERSION").to_owned())
}
