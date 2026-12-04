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
    /// The library, or the reason the database could not be opened.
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
        let library = match database {
            Ok(database) => LibraryHandle::ready(LibraryService::new(LibraryDeps::production(
                Arc::new(database),
                settings.clone(),
                events.clone(),
                &paths,
            ))),
            Err(error) => LibraryHandle::unavailable(Self::database_message(error)),
        };
        Self {
            paths,
            settings,
            events,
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
