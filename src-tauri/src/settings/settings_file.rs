use std::io::ErrorKind;
use std::path::PathBuf;

use crate::constants::paths::{
    SETTINGS_BAD_EXTENSION, SETTINGS_FILE_NAME, SETTINGS_TEMP_EXTENSION,
};
use crate::errors::AppError;
use crate::paths::AppPaths;
use crate::types::Settings;

/// The `settings.toml` file: reads it (quarantining a corrupt one) and writes it atomically.
#[derive(Debug)]
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(paths: &AppPaths) -> Self {
        Self {
            path: paths.config_dir().join(SETTINGS_FILE_NAME),
        }
    }

    /// Returns the stored settings, or defaults when the file is missing, unreadable or corrupt.
    /// A corrupt file is renamed to `settings.toml.bad` so the user can inspect it.
    pub fn load_or_default(&self) -> Settings {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => self.parse_or_quarantine(&text),
            Err(error) if error.kind() == ErrorKind::NotFound => Settings::default(),
            Err(error) => {
                tracing::warn!(path = %self.path.display(), %error, "settings file unreadable, using defaults");
                Settings::default()
            }
        }
    }

    /// Writes to a temporary sibling file, then renames it over the real one.
    pub fn save(&self, settings: &Settings) -> Result<(), AppError> {
        let text = toml::to_string_pretty(settings)
            .map_err(|error| AppError::Internal(format!("cannot encode settings: {error}")))?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temp = self.path.with_extension(SETTINGS_TEMP_EXTENSION);
        std::fs::write(&temp, text)?;
        std::fs::rename(&temp, &self.path)?;
        Ok(())
    }

    fn parse_or_quarantine(&self, text: &str) -> Settings {
        match toml::from_str(text) {
            Ok(settings) => settings,
            Err(error) => {
                tracing::warn!(path = %self.path.display(), %error, "settings file corrupt, using defaults");
                self.quarantine();
                Settings::default()
            }
        }
    }

    fn quarantine(&self) {
        let bad = self.path.with_extension(SETTINGS_BAD_EXTENSION);
        if let Err(error) = std::fs::rename(&self.path, &bad) {
            tracing::warn!(%error, "could not move the corrupt settings file aside");
        }
    }
}
