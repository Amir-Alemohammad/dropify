use std::path::Path;

use super::TrackRow;
use crate::constants::timing::NEW_BADGE_MAX_AGE;
use crate::metadata::CoverCache;
use crate::types::{NameSource, Track};

/// Applies the display-name rule (ADR-0005) to turn a stored row into a [`Track`].
pub struct TrackMapper;

impl TrackMapper {
    /// `previous_scan_at` is the last scan of the previous session (unix seconds); `None`
    /// means no scan has finished yet this session, so nothing is new. `now` (unix seconds) ends the
    /// "New" badge after a week. `covers` supplies the cached cover file path.
    pub fn to_track(
        row: &TrackRow,
        previous_scan_at: Option<i64>,
        now: i64,
        covers: &CoverCache,
    ) -> Track {
        let file_name = row.file_name().to_owned();
        let (title, title_source) = Self::pick_title(row, &file_name);
        let (artist, artist_source) = Self::pick_artist(row);
        let needs_tags = title_source == NameSource::FileName || artist.is_none();
        Track {
            id: row.id,
            rel_path: row.rel_path.clone(),
            file_name,
            format: row.format,
            duration_ms: row.duration_ms,
            title,
            title_source,
            artist,
            artist_source,
            album: Self::usable(&row.tag_album),
            cover_path: Self::cover_path(row, covers),
            first_seen_at: row.first_seen_at,
            is_new: Self::is_new(row, previous_scan_at, now),
            needs_tags,
            liked: row.liked_at.is_some(),
            liked_at: row.liked_at,
            play_count: row.play_count,
            last_error: row.last_error.clone(),
        }
    }

    /// "New" (R94): first seen after the previous session's last scan, within the badge's
    /// maximum age, and never played (completed or not).
    fn is_new(row: &TrackRow, previous_scan_at: Option<i64>, now: i64) -> bool {
        previous_scan_at.is_some_and(|at| row.first_seen_at > at)
            && row.first_seen_at > now - NEW_BADGE_MAX_AGE.as_secs() as i64
            && !row.has_play
    }

    /// The title the UI shows for `row`: the display-name rule, down to the file name.
    pub fn display_title(row: &TrackRow) -> String {
        let file_name = row.file_name();
        Self::pick_title(row, file_name)
            .0
            .unwrap_or_else(|| file_name.to_owned())
    }

    /// Only tracks with an embedded picture can have a cached cover, so others skip the stat.
    fn cover_path(row: &TrackRow, covers: &CoverCache) -> Option<String> {
        row.has_cover
            .then(|| covers.existing(&row.fingerprint))
            .flatten()
            .map(|path| path.to_string_lossy().into_owned())
    }

    fn pick_title(row: &TrackRow, file_name: &str) -> (Option<String>, NameSource) {
        let stem = Path::new(file_name)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.trim().is_empty());
        Self::pick(
            [
                (&row.override_title, NameSource::Override),
                (&row.tag_title, NameSource::Tags),
                (&row.guessed_title, NameSource::Guess),
            ],
            stem.map(|s| (s, NameSource::FileName)),
        )
    }

    /// A `None` artist reports `FileName` (there is no "none" source); the UI checks
    /// `artist` first.
    fn pick_artist(row: &TrackRow) -> (Option<String>, NameSource) {
        Self::pick(
            [
                (&row.override_artist, NameSource::Override),
                (&row.tag_artist, NameSource::Tags),
                (&row.guessed_artist, NameSource::Guess),
            ],
            None,
        )
    }

    /// First non-blank candidate wins; otherwise the fallback, or nothing sourced as a
    /// file name (the source reported for a missing value).
    fn pick(
        candidates: [(&Option<String>, NameSource); 3],
        fallback: Option<(String, NameSource)>,
    ) -> (Option<String>, NameSource) {
        for (value, source) in candidates {
            if let Some(text) = Self::usable(value) {
                return (Some(text), source);
            }
        }
        match fallback {
            Some((text, source)) => (Some(text), source),
            None => (None, NameSource::FileName),
        }
    }

    fn usable(value: &Option<String>) -> Option<String> {
        value
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    }
}
