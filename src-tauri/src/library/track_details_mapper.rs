use std::path::Path;

use super::TrackRow;
use crate::types::{Track, TrackDetails};

/// Builds [`TrackDetails`] from a stored row and its already mapped [`Track`].
pub struct TrackDetailsMapper;

impl TrackDetailsMapper {
    /// `folder` is the watched folder the row's relative path hangs off.
    pub fn to_details(row: &TrackRow, track: Track, folder: &Path) -> TrackDetails {
        TrackDetails {
            track,
            abs_path: folder.join(&row.rel_path).to_string_lossy().into_owned(),
            size: row.size,
            bitrate: row.bitrate,
            tag_title: row.tag_title.clone(),
            tag_artist: row.tag_artist.clone(),
            guessed_title: row.guessed_title.clone(),
            guessed_artist: row.guessed_artist.clone(),
            override_title: row.override_title.clone(),
            override_artist: row.override_artist.clone(),
        }
    }
}
