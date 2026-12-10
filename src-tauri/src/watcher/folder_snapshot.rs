use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::errors::AppError;
use crate::library::FolderWalker;
use crate::types::{FileStamp, ScanLimits};

/// The audio files of the folder with their size and time, for the polling fallback.
#[derive(Debug, Default)]
pub struct FolderSnapshot {
    files: HashMap<PathBuf, FileStamp>,
}

/// How a snapshot differs from the one before it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SnapshotChanges {
    /// New files and files whose size or time moved.
    pub appeared_or_changed: Vec<PathBuf>,
    /// At least one file is gone.
    pub any_vanished: bool,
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
