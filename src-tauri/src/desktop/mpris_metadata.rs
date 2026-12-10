use std::path::Path;

use mpris_server::{LoopStatus, Metadata, Time, TrackId as MprisTrackId};
use tracing::warn;

use super::FileUri;
use crate::constants::mpris::{
    MPRIS_EXTERNAL_TRACK_ID, MPRIS_FULL_VOLUME, MPRIS_MAX_VOLUME_LEVEL, MPRIS_TRACK_ID_PREFIX,
};
use crate::types::{RepeatMode, Track, TrackId};

/// Turns Dropify's tracks and player values into their MPRIS form and back (FR-009-1).
pub struct MprisMetadataMapper;

impl MprisMetadataMapper {
    /// `xesam:` and `mpris:` metadata of a library track.
    pub fn metadata(track: &Track) -> Metadata {
        let title = track
            .title
            .clone()
            .unwrap_or_else(|| track.file_name.clone());
        let mut builder = Metadata::builder()
            .trackid(Self::track_id(track.id))
            .title(title)
            .length(Self::time(track.duration_ms));
        if let Some(artist) = &track.artist {
            builder = builder.artist([artist.clone()]);
        }
        if let Some(album) = &track.album {
            builder = builder.album(album.clone());
        }
        if let Some(cover) = &track.cover_path {
            builder = builder.art_url(FileUri::from_path(Path::new(cover)));
        }
        builder.build()
    }

    /// Only an id and the length: a file played from outside the library, or a library track
    /// that cannot be read.
    pub fn minimal_metadata(track_id: MprisTrackId, duration_ms: u64) -> Metadata {
        Metadata::builder()
            .trackid(track_id)
            .length(Self::time(duration_ms))
            .build()
    }

    /// The object path that names a library track on the bus.
    pub fn track_id(id: TrackId) -> MprisTrackId {
        Self::object_path(format!("{MPRIS_TRACK_ID_PREFIX}{}", id.0))
    }

    pub fn external_track_id() -> MprisTrackId {
        Self::object_path(MPRIS_EXTERNAL_TRACK_ID.to_owned())
    }

    pub fn loop_status(repeat: RepeatMode) -> LoopStatus {
        match repeat {
            RepeatMode::Off => LoopStatus::None,
            RepeatMode::All => LoopStatus::Playlist,
            RepeatMode::One => LoopStatus::Track,
        }
    }

    pub fn repeat_mode(loop_status: LoopStatus) -> RepeatMode {
        match loop_status {
            LoopStatus::None => RepeatMode::Off,
            LoopStatus::Playlist => RepeatMode::All,
            LoopStatus::Track => RepeatMode::One,
        }
    }

    /// Level 0-100 as 0.0-1.0; muted reads as silent.
    pub fn volume(level: u8, muted: bool) -> f64 {
        if muted {
            return 0.0;
        }
        f64::from(level) / f64::from(MPRIS_MAX_VOLUME_LEVEL)
    }

    /// 0.0-1.0 as level 0-100; anything outside (or not a number) is clamped.
    pub fn volume_level(volume: f64) -> u8 {
        if volume.is_nan() {
            return 0;
        }
        let fraction = volume.clamp(0.0, MPRIS_FULL_VOLUME);
        (fraction * f64::from(MPRIS_MAX_VOLUME_LEVEL)).round() as u8
    }

    pub fn time(position_ms: u64) -> Time {
        Time::from_millis(i64::try_from(position_ms).unwrap_or(i64::MAX))
    }

    /// A bus time in milliseconds; before the start counts as the start.
    pub fn millis(time: Time) -> u64 {
        u64::try_from(time.as_millis()).unwrap_or(0)
    }

    /// Row ids are positive, so the path is valid; a path that is not (a negative id) is
    /// logged and reads as no track.
    fn object_path(path: String) -> MprisTrackId {
        MprisTrackId::try_from(path.as_str()).unwrap_or_else(|error| {
            warn!(%error, path, "invalid MPRIS track id");
            MprisTrackId::NO_TRACK
        })
    }
}
