use std::path::PathBuf;

use super::AudioFormat;

/// One audio file found under the watched folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// Path relative to the watched folder, `/`-separated.
    pub rel_path: String,
    pub abs_path: PathBuf,
    pub size: u64,
    /// Milliseconds since the Unix epoch.
    pub modified_at: i64,
    pub format: AudioFormat,
}
