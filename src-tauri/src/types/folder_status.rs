use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::AudioFormat;

/// State of the watched folder. `watching` and `watch_error` are filled by the watcher (spec 004).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct FolderStatus {
    pub path: String,
    pub exists: bool,
    pub watching: bool,
    pub watch_error: Option<String>,
    /// Present tracks per format, only formats that occur.
    pub counts_by_format: Vec<(AudioFormat, u32)>,
    /// Unix seconds; `None` before the first scan.
    pub last_scan_at: Option<i64>,
}
