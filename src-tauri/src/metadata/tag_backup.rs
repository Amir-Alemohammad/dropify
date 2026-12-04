use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::AppError;

/// A copy of a file, made before it is changed: `<backup dir>/<file name>.<timestamp>`.
pub struct TagBackup {
    original: PathBuf,
    copy: PathBuf,
}

impl TagBackup {
    pub fn create(backup_dir: &Path, original: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(backup_dir)?;
        let name = original.file_name().unwrap_or_default().to_string_lossy();
        let copy = backup_dir.join(format!("{name}.{}", Self::timestamp()));
        fs::copy(original, &copy)?;
        Ok(Self {
            original: original.to_path_buf(),
            copy,
        })
    }

    /// The write succeeded: the copy is no longer needed.
    pub fn discard(self) {
        if let Err(error) = fs::remove_file(&self.copy) {
            tracing::warn!(backup = %self.copy.display(), %error, "cannot delete the tag backup");
        }
    }

    /// Puts the copied bytes back over the file, then deletes the copy. When the copy cannot
    /// be put back it stays on disk and the error says where.
    pub fn restore(self) -> Result<(), AppError> {
        fs::copy(&self.copy, &self.original).map_err(|error| {
            AppError::tag_write_failed(format!(
                "the original could not be restored ({error}); its copy is at {}",
                self.copy.display()
            ))
        })?;
        self.discard();
        Ok(())
    }

    fn timestamp() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos())
    }
}
