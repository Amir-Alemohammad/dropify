use mpris_server::{Metadata, PlaybackStatus, Property, TrackId as MprisTrackId};

use super::MprisMetadataMapper;
use crate::types::{PlayerState, Track};

/// How a player state reads on the bus: the properties the sound menu and media keys use.
pub struct MprisStateView;

impl MprisStateView {
    /// A library track or a file from outside the library is held (playing or paused).
    pub fn loaded(state: &PlayerState) -> bool {
        state.current.is_some() || state.duration_ms > 0
    }

    pub fn track_id(state: &PlayerState) -> MprisTrackId {
        match state.current {
            Some(id) => MprisMetadataMapper::track_id(id),
            None if Self::loaded(state) => MprisMetadataMapper::external_track_id(),
            None => MprisTrackId::NO_TRACK,
        }
    }

    pub fn playback_status(state: &PlayerState) -> PlaybackStatus {
        if state.playing {
            PlaybackStatus::Playing
        } else if Self::loaded(state) {
            PlaybackStatus::Paused
        } else {
            PlaybackStatus::Stopped
        }
    }

    /// `track` is the library track of `state.current`, when it could be read.
    pub fn metadata(state: &PlayerState, track: Option<&Track>) -> Metadata {
        match track {
            Some(track) => MprisMetadataMapper::metadata(track),
            None if Self::loaded(state) => {
                MprisMetadataMapper::minimal_metadata(Self::track_id(state), state.duration_ms)
            }
            None => Metadata::new(),
        }
    }

    pub fn volume(state: &PlayerState) -> f64 {
        MprisMetadataMapper::volume(state.volume, state.muted)
    }

    /// Every player property that changes with the state.
    pub fn properties(state: &PlayerState, track: Option<&Track>) -> Vec<Property> {
        let loaded = Self::loaded(state);
        vec![
            Property::PlaybackStatus(Self::playback_status(state)),
            Property::LoopStatus(MprisMetadataMapper::loop_status(state.repeat)),
            Property::Shuffle(state.shuffle),
            Property::Metadata(Self::metadata(state, track)),
            Property::Volume(Self::volume(state)),
            Property::CanGoNext(loaded),
            Property::CanGoPrevious(loaded),
            Property::CanPlay(loaded),
            Property::CanPause(loaded),
            Property::CanSeek(loaded),
        ]
    }
}
