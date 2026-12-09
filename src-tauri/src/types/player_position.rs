use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where the playing track is (`player:position`), sent 4 times a second while playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct PlayerPosition {
    pub position_ms: u64,
}
