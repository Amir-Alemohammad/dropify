use super::TrackId;

/// The last position heard on a track, as `SeekDetector` keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeardPosition {
    pub current: Option<TrackId>,
    pub duration_ms: u64,
    pub position_ms: u64,
}
