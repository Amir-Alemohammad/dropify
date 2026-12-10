use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::settings_file::SettingsFile;
use super::settings_listeners::{SettingsListener, SettingsListeners};
use crate::constants::settings::WATCHED_FOLDER_CHANGE_MESSAGE;
use crate::errors::AppError;
use crate::paths::AppPaths;
use crate::types::{Settings, UiPrefs};

/// Holds the current settings in memory and keeps `settings.toml` in step with them.
#[derive(Debug)]
pub struct SettingsStore {
    file: SettingsFile,
    current: Mutex<Settings>,
    listeners: SettingsListeners,
}

impl SettingsStore {
    /// Loads the stored settings; never fails (see `SettingsFile::load_or_default`).
    pub fn load(paths: &AppPaths) -> Self {
        let file = SettingsFile::new(paths);
        let current = Mutex::new(file.load_or_default());
        Self {
            file,
            current,
            listeners: SettingsListeners::default(),
        }
    }

    /// Calls `listener` with the saved settings after every successful update. It runs while
    /// the store is locked, so it must not call back into the store.
    pub fn subscribe(&self, listener: SettingsListener) {
        self.listeners.add(listener);
    }

    pub fn get(&self) -> Settings {
        self.lock().clone()
    }

    /// Validates, persists and then adopts `settings`; returns the stored value.
    pub fn update(&self, settings: Settings) -> Result<Settings, AppError> {
        Self::validate(&settings)?;
        self.store(&mut self.lock(), settings)
    }

    /// Like [`Self::update`], but refuses a different watched folder (checked under the same
    /// lock, so a folder switch cannot slip in between). Only `choose_folder` switches it.
    /// The stored `ui` is kept whatever `settings.ui` holds: it changes only through
    /// [`Self::update_ui`], so a caller with an old snapshot cannot reset it.
    pub fn update_same_folder(&self, settings: Settings) -> Result<Settings, AppError> {
        Self::validate(&settings)?;
        let mut current = self.lock();
        if Path::new(&current.watched_folder) != Path::new(&settings.watched_folder) {
            return Err(AppError::InvalidInput(
                WATCHED_FOLDER_CHANGE_MESSAGE.to_owned(),
            ));
        }
        let settings = Settings {
            ui: current.ui.clone(),
            ..settings
        };
        self.store(&mut current, settings)
    }

    /// Saves only the watched folder on top of the latest settings, under one lock, so a
    /// UI-prefs save landing at the same time is not lost.
    pub fn update_folder(&self, path: &str) -> Result<Settings, AppError> {
        let mut current = self.lock();
        let settings = Settings {
            watched_folder: path.to_owned(),
            ..current.clone()
        };
        Self::validate(&settings)?;
        self.store(&mut current, settings)
    }

    /// Saves only the UI preferences on top of the latest settings, so the UI never has to
    /// send (or race with) the rest of them, the watched folder included.
    pub fn update_ui(&self, ui: UiPrefs) -> Result<Settings, AppError> {
        let mut current = self.lock();
        let settings = Settings {
            ui,
            ..current.clone()
        };
        self.store(&mut current, settings)
    }

    fn store(
        &self,
        current: &mut MutexGuard<'_, Settings>,
        settings: Settings,
    ) -> Result<Settings, AppError> {
        self.file.save(&settings)?;
        **current = settings.clone();
        self.listeners.notify(&settings);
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

    fn lock(&self) -> MutexGuard<'_, Settings> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
