use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{RepeatMode, TrackId};

/// Everything the UI shows about playback except the moving position (`player:state`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct PlayerState {
    /// The library track playing or paused; `None` for nothing or a file outside the library.
    pub current: Option<TrackId>,
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    /// 0-100.
    pub volume: u8,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub context_label: Option<String>,
}
