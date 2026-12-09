use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::TrackId;

/// A playlist as the UI sees it. `track_ids` lists present tracks only, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub track_ids: Vec<TrackId>,
    /// Place in the sidebar, dense from 0.
    pub position: u32,
}
