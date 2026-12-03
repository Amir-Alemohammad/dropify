use std::sync::Arc;

use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::library::{LibraryDeps, LibraryHandle, LibraryService};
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
    pub library: LibraryHandle,
}

impl AppState {
    pub fn new(
        paths: AppPaths,
        settings: SettingsStore,
        events: EventEmitter,
        database: Result<Database, AppError>,
    ) -> Self {
        let settings = Arc::new(settings);
        let (database, database_error, library) = match database {
            Ok(database) => {
                let database = Arc::new(database);
                let deps = LibraryDeps::production(
                    database.clone(),
                    settings.clone(),
                    events.clone(),
                    &paths,
                );
                let library = LibraryHandle::ready(LibraryService::new(deps));
                (Some(database), None, library)
            }
            Err(error) => {
                let message = Self::database_message(error);
                let library = LibraryHandle::unavailable(message.clone());
                (None, Some(message), library)
            }
        };
        Self {
            paths,
            settings,
            events,
            database,
            database_error,
            library,
        }
    }

    /// The error text without the `database error:` prefix, which `AppError::Database` adds.
    fn database_message(error: AppError) -> String {
        match error {
            AppError::Database(message) => message,
            other => other.to_string(),
        }
    }
}
