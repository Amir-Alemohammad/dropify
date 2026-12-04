use std::path::PathBuf;

/// A tag-write backup copy left behind by a write that never finished. Internal: never sent
/// to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanBackup {
    pub copy: PathBuf,
    /// The original file's path from the copy's sidecar; `None` when the sidecar is missing.
    pub original: Option<PathBuf>,
}
