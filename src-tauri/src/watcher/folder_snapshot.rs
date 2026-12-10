use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::errors::AppError;
use crate::library::FolderWalker;
use crate::types::{FileStamp, ScanLimits, SnapshotChanges};

/// The audio files of the folder with their size and time, for the polling fallback.
#[derive(Debug, Default)]
pub struct FolderSnapshot {
    files: HashMap<PathBuf, FileStamp>,
}

impl FolderSnapshot {
    pub fn take(root: &Path, limits: ScanLimits) -> Result<Self, AppError> {
        let files = FolderWalker::new(root, limits)
            .walk()?
            .into_iter()
            .map(|entry| {
                let stamp = entry.stamp();
                (entry.abs_path, stamp)
            })
            .collect();
        Ok(Self { files })
    }

    /// Files modified within `window` of now: downloads that may still be going on.
    pub fn modified_within(&self, window: Duration) -> Vec<PathBuf> {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as i64);
        let oldest = now_ms - window.as_millis() as i64;
        self.files
            .iter()
            .filter(|(_, stamp)| stamp.modified_at >= oldest)
            .map(|(path, _)| path.clone())
            .collect()
    }

    pub fn changes_since(&self, previous: &Self) -> SnapshotChanges {
        SnapshotChanges {
            appeared_or_changed: self
                .files
                .iter()
                .filter(|(path, stamp)| previous.files.get(*path) != Some(*stamp))
                .map(|(path, _)| path.clone())
                .collect(),
            any_vanished: previous
                .files
                .keys()
                .any(|path| !self.files.contains_key(path)),
        }
    }
}
