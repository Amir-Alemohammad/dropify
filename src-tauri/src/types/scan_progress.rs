use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Progress of a running scan (`library:scan-progress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ScanProgress {
    /// Files found in the folder.
    pub seen: u32,
    /// Files handled so far.
    pub read: u32,
}
