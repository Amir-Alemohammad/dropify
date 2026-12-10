use std::path::Path;
use std::sync::Arc;

use super::TrackRepository;
use crate::errors::AppError;
use crate::settings::SettingsStore;
use crate::types::FolderStatus;
use crate::watcher::WatchHealth;

/// Builds the [`FolderStatus`] of the watched folder from the settings and the database.
pub struct FolderStatusReader {
    repo: TrackRepository,
    settings: Arc<SettingsStore>,
    health: WatchHealth,
}

impl FolderStatusReader {
    pub fn new(repo: TrackRepository, settings: Arc<SettingsStore>, health: WatchHealth) -> Self {
        Self {
            repo,
            settings,
            health,
        }
    }

    /// `watching` and `watch_error` come from the folder watcher's health.
    pub fn read(&self) -> Result<FolderStatus, AppError> {
        let path = self.settings.get().watched_folder;
        Ok(FolderStatus {
            exists: Path::new(&path).is_dir(),
            path,
            watching: self.health.is_watching(),
            watch_error: self.health.error(),
            counts_by_format: self.repo.count_present_by_format()?,
            last_scan_at: self.repo.last_scan_at()?,
        })
    }
}
