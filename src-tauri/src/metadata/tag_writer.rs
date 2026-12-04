use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{ReadBackVerifier, TagBackup, TagFieldWriter, WriteVerifier};
use crate::errors::AppError;

/// Writes a track's title and artist into the audio file itself (FR-003-9): backs the file
/// up, writes, verifies by reading it back, and puts the original bytes back on any failure.
/// Never renames the file and never touches audio data.
pub struct TagWriter {
    backup_dir: PathBuf,
    verifier: Arc<dyn WriteVerifier>,
}

impl TagWriter {
    pub fn new(backup_dir: PathBuf) -> Self {
        Self::with_verifier(backup_dir, Arc::new(ReadBackVerifier))
    }

    /// A writer with its own check of the written file (tests swap it).
    pub fn with_verifier(backup_dir: PathBuf, verifier: Arc<dyn WriteVerifier>) -> Self {
        Self {
            backup_dir,
            verifier,
        }
    }

    /// Writes the given fields (`None` leaves a field as it is). Every failure is an
    /// `AppError::TagWrite` and leaves the file with its original bytes.
    pub fn write_title_artist(
        &self,
        abs_path: &Path,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        Self::ensure_writable(abs_path)?;
        let backup = TagBackup::create(&self.backup_dir, abs_path).map_err(Self::failed)?;
        match self.write_and_verify(abs_path, title, artist) {
            Ok(()) => {
                backup.discard();
                Ok(())
            }
            Err(error) => {
                backup.restore(&error)?;
                Err(Self::failed(error))
            }
        }
    }

    fn write_and_verify(
        &self,
        path: &Path,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        TagFieldWriter::write(path, title, artist)?;
        self.verifier.verify(path, title, artist)
    }

    /// Tries the real write open, so read-only files, folders and mounts are all caught
    /// before anything is copied or changed.
    fn ensure_writable(path: &Path) -> Result<(), AppError> {
        match OpenOptions::new().write(true).open(path) {
            Ok(_) => Ok(()),
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem
                ) =>
            {
                Err(AppError::tag_write_read_only())
            }
            Err(error) => Err(Self::failed(error)),
        }
    }

    fn failed(error: impl std::fmt::Display) -> AppError {
        AppError::tag_write_failed(error)
    }
}
