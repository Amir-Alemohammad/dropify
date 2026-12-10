use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What adding tracks to a playlist did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AddResult {
    pub added: u32,
    /// Tracks left out because the playlist already had them.
    pub skipped_duplicates: u32,
}
