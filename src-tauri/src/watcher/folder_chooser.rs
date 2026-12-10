use std::path::PathBuf;
use std::sync::Arc;

use super::FolderWatchController;
use crate::errors::AppError;
use crate::library::LibraryService;
use crate::settings::SettingsStore;
use crate::types::FolderStatus;

/// Chooses the watched folder: the watcher follows the new folder before it is scanned (R97),
/// and afterwards follows whatever the settings hold, however the choice ended.
pub struct FolderChooser {
    library: Arc<LibraryService>,
    watcher: Arc<FolderWatchController>,
    settings: Arc<SettingsStore>,
}

impl FolderChooser {
    pub fn new(
        library: Arc<LibraryService>,
        watcher: Arc<FolderWatchController>,
        settings: Arc<SettingsStore>,
    ) -> Self {
        Self {
            library,
            watcher,
            settings,
        }
    }

    /// Blocks while the old watcher stops and the new folder is scanned.
    pub fn choose(&self, path: &str) -> Result<FolderStatus, AppError> {
        let folder = LibraryService::validated_folder(path)?;
        self.watcher.restart(folder);
        let result = self.library.choose_folder(path);
        self.follow_stored_folder();
        result
    }

    /// The folder is saved before it is scanned, so a failed scan can still have changed it.
    fn follow_stored_folder(&self) {
        let stored = PathBuf::from(self.settings.get().watched_folder);
        if !self.watcher.is_watching(&stored) {
            self.watcher.restart(stored);
        }
    }
}
