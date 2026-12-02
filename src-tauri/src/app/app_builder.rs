use tauri::{Builder, Wry};

use super::AppState;
use crate::commands;
use crate::paths::AppPaths;

/// Assembles the Tauri builder: state, setup hooks and (later) commands and plugins.
#[derive(Debug, Default)]
pub struct AppBuilder;

impl AppBuilder {
    pub fn new() -> Self {
        Self
    }

    pub fn build(self, builder: Builder<Wry>) -> Builder<Wry> {
        builder
            .setup(|app| {
                let paths = AppPaths::from_env()?;
                paths.ensure_dirs()?;
                tauri::Manager::manage(app, AppState::new(paths));
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![commands::app::app_version])
    }
}
