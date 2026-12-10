use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Track;

/// Downloads that arrived close together (`library:new-tracks`), for the UI's toast (FR-004-6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct NewTracks {
    pub tracks: Vec<Track>,
}
