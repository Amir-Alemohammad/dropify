use std::path::Path;
use std::sync::Arc;

use super::TrackRepository;
use crate::errors::AppError;
use crate::settings::SettingsStore;
use crate::types::FolderStatus;

/// Builds the [`FolderStatus`] of the watched folder from the settings and the database.
pub struct FolderStatusReader {
    repo: TrackRepository,
    settings: Arc<SettingsStore>,
}

impl FolderStatusReader {
    pub fn new(repo: TrackRepository, settings: Arc<SettingsStore>) -> Self {
        Self { repo, settings }
    }

    /// `watching` and `watch_error` stay off until the watcher (spec 004) fills them.
    pub fn read(&self) -> Result<FolderStatus, AppError> {
        let path = self.settings.get().watched_folder;
        Ok(FolderStatus {
            exists: Path::new(&path).is_dir(),
            path,
            watching: false,
            watch_error: None,
            counts_by_format: self.repo.count_present_by_format()?,
            last_scan_at: self.repo.last_scan_at()?,
        })
    }
}
