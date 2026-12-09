use super::{PlayContext, RepeatMode, TrackId};

/// What the player keeps between runs (FR-005-16): the track held, where it was, and the
/// queue and settings around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedSession {
    pub current_track_id: Option<TrackId>,
    pub position_ms: u64,
    pub context: PlayContext,
    pub up_next: Vec<TrackId>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    /// 0-100.
    pub volume: u8,
    pub muted: bool,
}
