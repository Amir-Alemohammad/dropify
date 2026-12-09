use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::TrackId;

/// What the Previous button does (FR-005-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum PreviousAction {
    /// Start the current track again.
    Restart,
    /// Go to this earlier track.
    Go(TrackId),
}
