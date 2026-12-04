use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Track;

/// A track with the file facts and every name source behind its displayed title and artist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct TrackDetails {
    pub track: Track,
    pub abs_path: String,
    /// Bytes.
    pub size: u64,
    /// Kilobits per second, when known.
    pub bitrate: Option<u32>,
    pub tag_title: Option<String>,
    pub tag_artist: Option<String>,
    pub guessed_title: Option<String>,
    pub guessed_artist: Option<String>,
    pub override_title: Option<String>,
    pub override_artist: Option<String>,
}
