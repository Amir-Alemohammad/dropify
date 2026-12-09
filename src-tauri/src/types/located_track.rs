use std::path::PathBuf;

use super::TrackId;

/// A track the player can hand to the audio engine: where its file is and what to call it.
/// Internal: never sent to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedTrack {
    /// `None` for a file outside the library, which is never stored or recorded.
    pub id: Option<TrackId>,
    pub path: PathBuf,
    pub title: String,
    pub duration_ms: u64,
    /// The track carries a stored error from an earlier failed play.
    pub had_error: bool,
}
