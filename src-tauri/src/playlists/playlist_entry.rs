use crate::types::TrackId;

/// One `playlist_items` row with whether its track is present. Internal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaylistEntry {
    pub position: u32,
    pub track_id: TrackId,
    /// `false` while the track's file is missing; the row is kept for when it returns.
    pub present: bool,
}
