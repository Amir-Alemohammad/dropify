use std::sync::Mutex;

use super::settings_file::SettingsFile;
use crate::errors::AppError;
use crate::paths::AppPaths;
use crate::types::Settings;

/// Holds the current settings in memory and keeps `settings.toml` in step with them.
#[derive(Debug)]
pub struct SettingsStore {
    file: SettingsFile,
    current: Mutex<Settings>,
}

impl SettingsStore {
    /// Loads the stored settings; never fails (see `SettingsFile::load_or_default`).
    pub fn load(paths: &AppPaths) -> Self {
        let file = SettingsFile::new(paths);
        let current = Mutex::new(file.load_or_default());
        Self { file, current }
    }

    pub fn get(&self) -> Settings {
        self.lock().clone()
    }

    /// Validates, persists and then adopts `settings`; returns the stored value.
    pub fn update(&self, settings: Settings) -> Result<Settings, AppError> {
        Self::validate(&settings)?;
        let mut current = self.lock();
        self.file.save(&settings)?;
        *current = settings.clone();
        Ok(settings)
    }

    fn validate(settings: &Settings) -> Result<(), AppError> {
        if settings.watched_folder.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "the watched folder must not be empty".to_owned(),
            ));
        }
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Settings> {
        self.current
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
