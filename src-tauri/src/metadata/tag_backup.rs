use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::constants::tag_writing::{
    TAG_BACKUP_COMPARE_CHUNK, TAG_BACKUP_MODE, TAG_BACKUP_SIDECAR_EXTENSION,
};
use crate::errors::AppError;

/// A copy of a file, made before it is changed: `<backup dir>/<file name>.<timestamp>.<n>`,
/// with `<copy>.path` beside it holding the original's full path. Both are on disk (synced)
/// before the original is touched, so a copy left by a crash can be matched to its file.
///
/// The copy puts the original back when it is dropped without `discard` or `restore`, so a
/// panic while the file is being changed still restores it.
pub struct TagBackup {
    original: PathBuf,
    copy: PathBuf,
    sidecar: PathBuf,
    modified: Option<SystemTime>,
    permissions: Option<Permissions>,
    finished: bool,
}

impl TagBackup {
    /// The sidecar that records the original path of `copy`.
    pub fn sidecar_of(copy: &Path) -> PathBuf {
        let mut name = copy.as_os_str().to_owned();
        name.push(format!(".{TAG_BACKUP_SIDECAR_EXTENSION}"));
        PathBuf::from(name)
    }

    /// Copies the file under a name no other backup has, records where it came from, and
    /// syncs both to disk. A failed backup leaves nothing behind.
    pub fn create(backup_dir: &Path, original: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(backup_dir)?;
        let name = original.file_name().unwrap_or_default().to_string_lossy();
        let (target, copy) = Self::open_unique(backup_dir, &name)?;
        let sidecar = Self::sidecar_of(&copy);
        if let Err(error) = Self::fill(target, original, &sidecar, backup_dir) {
            let _ = fs::remove_file(&copy);
            let _ = fs::remove_file(&sidecar);
            return Err(error.into());
        }
        let metadata = fs::metadata(original).ok();
        Ok(Self {
            original: original.to_path_buf(),
            copy,
            sidecar,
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
            AppError::tag_write(format!(
                "{}; the original could not be restored ({error}); its copy is at {}",
                cause.reason(),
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
            AppError::tag_write(format!(
                "{}; the original content was restored, but its permissions or \
                 modification time were not ({error})",
                cause.reason()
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
        let (mut a, mut b) = (
            vec![0; TAG_BACKUP_COMPARE_CHUNK],
            vec![0; TAG_BACKUP_COMPARE_CHUNK],
        );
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

    /// Copies the bytes, writes the sidecar, and syncs both files and the folder entry.
    fn fill(mut target: File, original: &Path, sidecar: &Path, dir: &Path) -> io::Result<()> {
        io::copy(&mut File::open(original)?, &mut target)?;
        target.sync_all()?;
        let mut record = Self::open_private(sidecar)?;
        record.write_all(original.as_os_str().as_bytes())?;
        record.sync_all()?;
        File::open(dir)?.sync_all()
    }

    fn open_unique(dir: &Path, name: &str) -> io::Result<(File, PathBuf)> {
        let stamp = Self::timestamp();
        for attempt in 0u32.. {
            let path = dir.join(format!("{name}.{stamp}.{attempt}"));
            match Self::open_private(&path) {
                Ok(file) => return Ok((file, path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        unreachable!("the attempt counter does not run out")
    }

    fn open_private(path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(TAG_BACKUP_MODE)
            .open(path)
    }

    /// Deletes the copy and its sidecar.
    fn remove_copy(&self) {
        for file in [&self.copy, &self.sidecar] {
            if let Err(error) = fs::remove_file(file) {
                tracing::warn!(backup = %file.display(), %error, "cannot delete the tag backup");
            }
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
