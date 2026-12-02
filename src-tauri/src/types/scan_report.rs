use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What one library scan did. `total` is the number of present tracks afterwards.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct ScanReport {
    pub added: u32,
    pub updated: u32,
    pub missing: u32,
    pub restored: u32,
    pub total: u32,
    /// Unix seconds.
    pub finished_at: i64,
}
