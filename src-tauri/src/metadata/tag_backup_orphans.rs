use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use super::TagBackup;
use crate::constants::tag_writing::TAG_BACKUP_SIDECAR_EXTENSION;
use crate::types::OrphanBackup;

/// Finds tag-write backups that a crash or kill left in the backup folder. It only reports
/// them: nothing is restored or deleted, so the user's copy is never lost.
pub struct TagBackupOrphans {
    dir: PathBuf,
}

impl TagBackupOrphans {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Every leftover copy with the original path its sidecar records.
    pub fn find(&self) -> Vec<OrphanBackup> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut orphans: Vec<OrphanBackup> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| !Self::is_sidecar(path))
            .map(|copy| OrphanBackup {
                original: Self::original_of(&copy),
                copy,
            })
            .collect();
        orphans.sort_by(|a, b| a.copy.cmp(&b.copy));
        orphans
    }

    /// Logs each leftover copy as a warning (startup).
    pub fn log(&self) {
        for orphan in self.find() {
            match &orphan.original {
                Some(original) => tracing::warn!(
                    copy = %orphan.copy.display(),
                    original = %original.display(),
                    "a tag write did not finish; its backup copy was kept"
                ),
                None => tracing::warn!(
                    copy = %orphan.copy.display(),
                    "a tag backup copy without a record of its original was kept"
                ),
            }
        }
    }

    fn is_sidecar(path: &Path) -> bool {
        path.extension() == Some(OsStr::new(TAG_BACKUP_SIDECAR_EXTENSION))
    }

    fn original_of(copy: &Path) -> Option<PathBuf> {
        fs::read(TagBackup::sidecar_of(copy))
            .ok()
            .map(|bytes| PathBuf::from(OsStr::from_bytes(&bytes)))
    }
}
