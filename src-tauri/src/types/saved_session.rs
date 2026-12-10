use super::{PlayContext, RepeatMode, TrackId};

/// What the player keeps between runs (FR-005-16): the track held, where it was, and the
/// queue and settings around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedSession {
    pub current_track_id: Option<TrackId>,
    pub position_ms: u64,
    pub context: PlayContext,
    pub up_next: Vec<TrackId>,
    /// The order the rest of the context plays in (shuffled or not), and the index of the last
    /// track reached in it, so the same tracks follow after a restart.
    pub order: Vec<TrackId>,
    pub order_cursor: Option<usize>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    /// 0-100.
    pub volume: u8,
    pub muted: bool,
}

impl SavedSession {
    /// A session holding only the volume and mute: no track, an empty context and queue (R106).
    pub fn volume_only(volume: u8, muted: bool) -> Self {
        Self {
            current_track_id: None,
            position_ms: 0,
            context: PlayContext::empty(),
            up_next: Vec::new(),
            order: Vec::new(),
            order_cursor: None,
            shuffle: false,
            repeat: RepeatMode::default(),
            volume,
            muted,
        }
    }
}
