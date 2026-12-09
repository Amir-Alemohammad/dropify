use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::TrackId;

/// The queue as the UI shows it: now playing, up next, and the start of the rest of the context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct QueueSnapshot {
    pub current: Option<TrackId>,
    pub up_next: Vec<TrackId>,
    /// The first tracks of the rest of the context, capped at the requested limit.
    pub then: Vec<TrackId>,
    /// How many tracks remain in the rest of the context, including those not in `then`.
    pub then_total: u32,
}
