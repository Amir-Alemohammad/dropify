use std::sync::Arc;

use super::ServiceHandle;
use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::library::{LibraryDeps, LibraryService, SystemClock};
use crate::paths::AppPaths;
use crate::player::{PlayerDeps, PlayerService, RodioOutput};
use crate::playlists::PlaylistService;
use crate::settings::SettingsStore;
use crate::watcher::{
    FolderChooser, FolderWatchController, PendingDownloads, WatchHealth, WatcherDeps,
};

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
    /// The folder watcher, or the reason the database could not be opened.
    pub watcher: ServiceHandle<FolderWatchController>,
    /// Chooses the watched folder and keeps the watcher on it.
    pub chooser: ServiceHandle<FolderChooser>,
}

impl AppState {
    pub fn new(
        paths: AppPaths,
        settings: SettingsStore,
        events: EventEmitter,
        database: Result<Database, AppError>,
    ) -> Self {
        let settings = Arc::new(settings);
        let (library, player, playlists, watcher, chooser) = match database {
            Ok(database) => {
                let database = Arc::new(database);
                let mut library_deps = LibraryDeps::production(
                    database.clone(),
                    settings.clone(),
                    events.clone(),
                    &paths,
                );
                let pending = PendingDownloads::new();
                let health = WatchHealth::new();
                library_deps.pending = pending.clone();
                library_deps.watch_health = health.clone();
                let limits = library_deps.limits;
                let library = Arc::new(LibraryService::new(library_deps));
                let watcher = Arc::new(FolderWatchController::new(WatcherDeps::production(
                    library.clone(),
                    pending,
                    health,
                    limits,
                )));
                let chooser =
                    FolderChooser::new(library.clone(), watcher.clone(), settings.clone());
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
                    ServiceHandle::shared(library),
                    ServiceHandle::ready(player),
                    ServiceHandle::ready(playlists),
                    ServiceHandle::shared(watcher),
                    ServiceHandle::ready(chooser),
                )
            }
            Err(error) => {
                let message = Self::database_message(error);
                (
                    ServiceHandle::unavailable(message.clone()),
                    ServiceHandle::unavailable(message.clone()),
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
            watcher,
            chooser,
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
