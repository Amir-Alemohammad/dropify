use std::path::Path;

use crate::errors::AppError;
use crate::types::AudioFormat;

/// Checks a path given from outside the app (a command line argument, a D-Bus call) before
/// the player opens it: opening a pipe or a device would block, and a relative path would
/// resolve against the process's working directory.
pub(super) struct ExternalPathCheck;

impl ExternalPathCheck {
    /// Refuses with `InvalidInput` unless `path` is absolute, an existing regular file, and
    /// has a supported audio extension.
    pub(super) fn validate(path: &Path) -> Result<(), AppError> {
        if !path.is_absolute() {
            return Err(Self::refuse(path, "the path is not absolute"));
        }
        if !path.metadata().is_ok_and(|meta| meta.is_file()) {
            return Err(Self::refuse(path, "it is not an existing file"));
        }
        if !Self::has_audio_extension(path) {
            return Err(Self::refuse(path, "it is not a supported audio file"));
        }
        Ok(())
    }

    fn has_audio_extension(path: &Path) -> bool {
        path.extension()
            .and_then(|extension| AudioFormat::from_extension(&extension.to_string_lossy()))
            .is_some()
    }

    fn refuse(path: &Path, reason: &str) -> AppError {
        AppError::InvalidInput(format!("cannot play {}: {reason}", path.display()))
    }
}
