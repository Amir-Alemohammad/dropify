use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ContextKind, TrackId};

/// The list a track was started from, saved as track IDs when playback starts (FR-005-3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct PlayContext {
    pub kind: ContextKind,
    pub label: String,
    pub track_ids: Vec<TrackId>,
}

impl PlayContext {
    /// A context with no tracks, used before anything has been played.
    pub fn empty() -> Self {
        Self {
            kind: ContextKind::All,
            label: String::new(),
            track_ids: Vec::new(),
        }
    }
}
