use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Stable identifier of a track (the `tracks.id` row id).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct TrackId(pub i64);
