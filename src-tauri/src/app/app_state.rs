use std::sync::Arc;

use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::paths::AppPaths;
use crate::settings::SettingsStore;

/// Shared state managed by Tauri. Grows as services are added.
#[derive(Debug, Clone)]
pub struct AppState {
    pub paths: AppPaths,
    pub settings: Arc<SettingsStore>,
    pub events: EventEmitter,
    /// `None` when the database could not be opened; `database_error` then says why.
    pub database: Option<Arc<Database>>,
    pub database_error: Option<String>,
}

impl AppState {
    pub fn new(
        paths: AppPaths,
        settings: SettingsStore,
        events: EventEmitter,
        database: Result<Database, AppError>,
    ) -> Self {
        let (database, database_error) = match database {
            Ok(database) => (Some(Arc::new(database)), None),
            Err(error) => (None, Some(error.to_string())),
        };
        Self {
            paths,
            settings: Arc::new(settings),
            events,
            database,
            database_error,
        }
    }
}
