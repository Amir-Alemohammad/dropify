use std::sync::Arc;

use tauri::{Builder, Manager, Wry};

use super::{AppState, Logger};
use crate::commands;
use crate::events::EventEmitter;
use crate::paths::AppPaths;
use crate::settings::SettingsStore;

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
                app.manage(Logger::init(&paths)?);
                let settings = SettingsStore::load(&paths);
                app.manage(AppState::new(
                    paths,
                    settings,
                    EventEmitter::new(Arc::new(app.handle().clone())),
                ));
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![
                commands::app::app_version,
                commands::settings::get_settings,
                commands::settings::update_settings,
            ])
    }
}
