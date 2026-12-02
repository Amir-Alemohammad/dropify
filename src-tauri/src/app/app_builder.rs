use std::sync::Arc;

use tauri::{App, AppHandle, Builder, Manager, RunEvent, Wry};

use super::{AppState, Logger, LoggerSlot};
use crate::commands;
use crate::constants::db::DB_FILE_NAME;
use crate::db::Database;
use crate::errors::AppError;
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
                let state = Self::create_state(app)?;
                app.manage(state);
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![
                commands::app::app_version,
                commands::settings::get_settings,
                commands::settings::update_settings,
            ])
    }

    /// Handles run-loop events; on exit it drops the logger guard so the last lines are written.
    pub fn on_run_event(handle: &AppHandle<Wry>, event: RunEvent) {
        if matches!(event, RunEvent::Exit) {
            if let Some(slot) = handle.try_state::<LoggerSlot>() {
                slot.release();
            }
        }
    }

    /// Builds every service; each later spec adds its wiring here.
    fn create_state(app: &App<Wry>) -> Result<AppState, AppError> {
        let paths = AppPaths::from_env()?;
        paths.ensure_dirs()?;
        app.manage(LoggerSlot::new(Logger::init(&paths)?));
        let settings = SettingsStore::load(&paths);
        let events = EventEmitter::new(Arc::new(app.handle().clone()));
        let database = Database::open(&paths.data_dir().join(DB_FILE_NAME));
        if let Err(error) = &database {
            tracing::error!("could not open the library database: {error}");
        }
        Ok(AppState::new(paths, settings, events, database))
    }
}
