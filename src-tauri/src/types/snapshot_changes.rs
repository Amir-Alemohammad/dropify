use std::path::PathBuf;

/// How a folder snapshot differs from the one before it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SnapshotChanges {
    /// New files and files whose size or time moved.
    pub appeared_or_changed: Vec<PathBuf>,
    /// At least one file is gone.
    pub any_vanished: bool,
}
