use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::AppError;

const COMPARE_CHUNK: usize = 64 * 1024;
/// The copy is private to the user, whatever the original's mode is.
const BACKUP_MODE: u32 = 0o600;

/// A copy of a file, made before it is changed: `<backup dir>/<file name>.<timestamp>`.
///
/// The copy puts the original back when it is dropped without `discard` or `restore`, so a
/// panic while the file is being changed still restores it.
pub struct TagBackup {
    original: PathBuf,
    copy: PathBuf,
    modified: Option<SystemTime>,
    permissions: Option<Permissions>,
    finished: bool,
}

impl TagBackup {
    /// Copies the file under a name no other backup has. A failed copy leaves nothing behind.
    pub fn create(backup_dir: &Path, original: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(backup_dir)?;
        let name = original.file_name().unwrap_or_default().to_string_lossy();
        let (mut target, copy) = Self::open_unique(backup_dir, &name)?;
        let copied = File::open(original).and_then(|mut source| io::copy(&mut source, &mut target));
        if let Err(error) = copied {
            drop(target);
            let _ = fs::remove_file(&copy);
            return Err(error.into());
        }
        let metadata = fs::metadata(original).ok();
        Ok(Self {
            original: original.to_path_buf(),
            copy,
            modified: metadata.as_ref().and_then(|m| m.modified().ok()),
            permissions: metadata.map(|m| m.permissions()),
            finished: false,
        })
    }

    /// The write succeeded: the copy is no longer needed.
    pub fn discard(mut self) {
        self.finished = true;
        self.remove_copy();
    }

    /// Puts the original bytes, permissions and modification time back, then deletes the copy.
    /// A file that was never changed is left alone. When the copy cannot be put back it stays
    /// on disk, and the error names it and the failure (`cause`) that made the restore needed.
    /// When only the permissions or time cannot be put back, the error says so: the content
    /// is restored.
    pub fn restore(mut self, cause: &AppError) -> Result<(), AppError> {
        self.finished = true;
        let rewritten = self.put_back_content().map_err(|error| {
            AppError::tag_write_failed(format!(
                "{cause}; the original could not be restored ({error}); its copy is at {}",
                self.copy.display()
            ))
        })?;
        let metadata = if rewritten {
            self.put_back_metadata()
        } else {
            Ok(())
        };
        self.remove_copy();
        metadata.map_err(|error| {
            tracing::warn!(file = %self.original.display(), %error, "restored content, not metadata");
            AppError::tag_write_failed(format!(
                "{cause}; the original content was restored, but its permissions or \
                 modification time were not ({error})"
            ))
        })
    }

    fn put_back(&self) -> io::Result<()> {
        if self.put_back_content()? {
            self.put_back_metadata()?;
        }
        Ok(())
    }

    /// Copies the saved bytes back; false when the file had not changed.
    fn put_back_content(&self) -> io::Result<bool> {
        if self.original_is_unchanged()? {
            return Ok(false);
        }
        fs::copy(&self.copy, &self.original)?;
        Ok(true)
    }

    fn put_back_metadata(&self) -> io::Result<()> {
        if let Some(permissions) = &self.permissions {
            fs::set_permissions(&self.original, permissions.clone())?;
        }
        if let Some(modified) = self.modified {
            OpenOptions::new()
                .write(true)
                .open(&self.original)?
                .set_modified(modified)?;
        }
        Ok(())
    }

    fn original_is_unchanged(&self) -> io::Result<bool> {
        let (original, copy) = (File::open(&self.original)?, File::open(&self.copy)?);
        if original.metadata()?.len() != copy.metadata()?.len() {
            return Ok(false);
        }
        Self::same_bytes(original, copy)
    }

    fn same_bytes(mut first: File, mut second: File) -> io::Result<bool> {
        let (mut a, mut b) = (vec![0; COMPARE_CHUNK], vec![0; COMPARE_CHUNK]);
        loop {
            let read = first.read(&mut a)?;
            if read == 0 {
                return Ok(true);
            }
            second.read_exact(&mut b[..read])?;
            if a[..read] != b[..read] {
                return Ok(false);
            }
        }
    }

    fn open_unique(dir: &Path, name: &str) -> io::Result<(File, PathBuf)> {
        let stamp = Self::timestamp();
        for attempt in 0u32.. {
            let path = dir.join(format!("{name}.{stamp}.{attempt}"));
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(BACKUP_MODE)
                .open(&path)
            {
                Ok(file) => return Ok((file, path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        unreachable!("the attempt counter does not run out")
    }

    fn remove_copy(&self) {
        if let Err(error) = fs::remove_file(&self.copy) {
            tracing::warn!(backup = %self.copy.display(), %error, "cannot delete the tag backup");
        }
    }

    fn timestamp() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos())
    }
}

impl Drop for TagBackup {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        match self.put_back() {
            Ok(()) => self.remove_copy(),
            Err(error) => tracing::error!(
                backup = %self.copy.display(), %error, "cannot restore the file after a panic"
            ),
        }
    }
}
