use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::TrackId;

/// A track that failed to play (`player:error`): "Couldn't play <title>: <reason>".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct PlayerError {
    /// `None` for a file outside the library.
    pub track_id: Option<TrackId>,
    pub message: String,
}
