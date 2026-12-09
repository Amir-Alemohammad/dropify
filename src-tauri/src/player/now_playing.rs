use super::listen_meter::ListenMeter;
use crate::types::{LocatedTrack, TrackId};

/// The track the player holds and how much of it has been heard since it started.
#[derive(Debug)]
pub(super) struct NowPlaying {
    track: LocatedTrack,
    meter: ListenMeter,
}

impl NowPlaying {
    pub(super) fn new(track: LocatedTrack, start_ms: u64) -> Self {
        Self {
            track,
            meter: ListenMeter::starting_at(start_ms),
        }
    }

    pub(super) fn track(&self) -> &LocatedTrack {
        &self.track
    }

    pub(super) fn hear(&mut self, position_ms: u64) {
        self.meter.hear(position_ms);
    }

    pub(super) fn jump(&mut self) {
        self.meter.jump();
    }

    /// The play to record for this track, `(id, completed)`, and a fresh meter. Nothing for a
    /// file outside the library or a track not heard at all.
    pub(super) fn take_play(&mut self) -> Option<(TrackId, bool)> {
        let meter = std::mem::take(&mut self.meter);
        let id = self.track.id?;
        meter
            .heard_anything()
            .then(|| (id, meter.is_complete(self.track.duration_ms)))
    }

    /// Forgets what was heard: a failed track is not a play.
    pub(super) fn discard_play(&mut self) {
        self.meter = ListenMeter::default();
    }

    /// The track played to its end: its stored error, if any, is now out of date. Returns the
    /// id whose error to clear.
    pub(super) fn take_stale_error(&mut self) -> Option<TrackId> {
        let had_error = std::mem::replace(&mut self.track.had_error, false);
        self.track.id.filter(|_| had_error)
    }
}
