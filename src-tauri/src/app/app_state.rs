use std::sync::Arc;

use super::ServiceHandle;
use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::library::SystemClock;
use crate::library::{LibraryDeps, LibraryService};
use crate::paths::AppPaths;
use crate::player::{PlayerDeps, PlayerService, RodioOutput};
use crate::playlists::PlaylistService;
use crate::settings::SettingsStore;

/// Shared state managed by Tauri. Grows as services are added.
#[derive(Debug, Clone)]
pub struct AppState {
    pub paths: AppPaths,
    pub settings: Arc<SettingsStore>,
    pub events: EventEmitter,
    /// The library, or the reason the database could not be opened.
    pub library: ServiceHandle<LibraryService>,
    /// The player on the sound card, or the reason the database could not be opened.
    pub player: ServiceHandle<PlayerService>,
    /// Playlists and likes, or the reason the database could not be opened.
    pub playlists: ServiceHandle<PlaylistService>,
}

impl AppState {
    pub fn new(
        paths: AppPaths,
        settings: SettingsStore,
        events: EventEmitter,
        database: Result<Database, AppError>,
    ) -> Self {
        let settings = Arc::new(settings);
        let (library, player, playlists) = match database {
            Ok(database) => {
                let database = Arc::new(database);
                let library = LibraryService::new(LibraryDeps::production(
                    database.clone(),
                    settings.clone(),
                    events.clone(),
                    &paths,
                ));
                let playlists = PlaylistService::new(
                    database.clone(),
                    Arc::new(SystemClock),
                    library.catalog(),
                    events.clone(),
                );
                let player = PlayerService::start(PlayerDeps::new(
                    database,
                    settings.clone(),
                    events.clone(),
                    library.catalog(),
                    Box::new(RodioOutput::new()),
                ));
                player.restore();
                (
                    ServiceHandle::ready(library),
                    ServiceHandle::ready(player),
                    ServiceHandle::ready(playlists),
                )
            }
            Err(error) => {
                let message = Self::database_message(error);
                (
                    ServiceHandle::unavailable(message.clone()),
                    ServiceHandle::unavailable(message.clone()),
                    ServiceHandle::unavailable(message),
                )
            }
        };
        Self {
            paths,
            settings,
            events,
            library,
            player,
            playlists,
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
