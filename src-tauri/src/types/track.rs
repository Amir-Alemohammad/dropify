use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{AudioFormat, NameSource, TrackId};

/// A library track as the UI sees it, after the display-name rule has been applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct Track {
    pub id: TrackId,
    /// Relative to the watched folder.
    pub rel_path: String,
    /// Raw file name.
    pub file_name: String,
    pub format: AudioFormat,
    pub duration_ms: u64,
    /// Display title after the rule.
    pub title: Option<String>,
    pub title_source: NameSource,
    /// Display artist after the rule.
    pub artist: Option<String>,
    /// A `None` artist reports `FileName`; the UI checks `artist` first.
    pub artist_source: NameSource,
    pub album: Option<String>,
    /// Absolute path in the cover cache.
    pub cover_path: Option<String>,
    /// Unix seconds.
    pub first_seen_at: i64,
    pub is_new: bool,
    pub needs_tags: bool,
    pub liked: bool,
    /// Unix seconds; `None` while the track is not liked.
    pub liked_at: Option<i64>,
    pub play_count: u32,
    pub last_error: Option<String>,
}
