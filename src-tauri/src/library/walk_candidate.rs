use std::path::PathBuf;

use crate::types::FileEntry;

/// A walked file plus what is needed to drop duplicates reached through symlinks.
pub(super) struct WalkCandidate {
    pub entry: FileEntry,
    pub canonical: PathBuf,
    pub is_alias: bool,
}
