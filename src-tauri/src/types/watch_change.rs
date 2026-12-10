use std::path::PathBuf;

use super::FileActivity;

/// What one file-system event means for the watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchChange {
    /// A file is being written or was closed.
    Activity(PathBuf, FileActivity),
    /// A path stopped existing there (deleted, or renamed away).
    Gone(PathBuf),
    /// Something changed that only a rescan can sort out.
    RescanNeeded,
}
