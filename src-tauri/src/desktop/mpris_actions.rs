use std::sync::Arc;

use mpris_server::{LoopStatus, Time, TrackId as MprisTrackId};

use super::{MprisMetadataMapper, MprisPlayer, MprisStateView};
use crate::errors::AppError;

/// Turns MPRIS method calls and property writes into player calls (FR-009-2).
pub struct MprisActions {
    player: Arc<dyn MprisPlayer>,
}

impl MprisActions {
    pub fn new(player: Arc<dyn MprisPlayer>) -> Self {
        Self { player }
    }

    pub fn play_pause(&self) -> Result<(), AppError> {
        self.player.toggle_play().map(drop)
    }

    pub fn play(&self) -> Result<(), AppError> {
        self.player.play().map(drop)
    }

    pub fn pause(&self) -> Result<(), AppError> {
        self.player.pause().map(drop)
    }

    /// Dropify has no stopped state: Stop holds the track paused.
    pub fn stop(&self) -> Result<(), AppError> {
        self.pause()
    }

    pub fn next(&self) -> Result<(), AppError> {
        self.player.next().map(drop)
    }

    pub fn previous(&self) -> Result<(), AppError> {
        self.player.previous().map(drop)
    }

    /// Moves by `offset` from the current position. Before the start means the start; past
    /// the end goes to the next track, as the MPRIS spec asks (when the length is known).
    pub fn seek_by(&self, offset: Time) -> Result<(), AppError> {
        let state = self.player.state()?;
        if !MprisStateView::loaded(&state) {
            return Ok(());
        }
        let target = MprisMetadataMapper::time(state.position_ms).saturating_add(offset);
        let target_ms = MprisMetadataMapper::millis(target);
        if Self::past_end(target_ms, state.duration_ms) {
            return self.next();
        }
        self.player.seek(target_ms).map(drop)
    }

    /// Moves to `position` on the track named by `track_id`. A stale id (the track changed
    /// since the client read it) or a position outside the track is ignored.
    pub fn set_position(&self, track_id: &MprisTrackId, position: Time) -> Result<(), AppError> {
        let state = self.player.state()?;
        let current =
            MprisStateView::loaded(&state) && *track_id == MprisStateView::track_id(&state);
        let position_ms = MprisMetadataMapper::millis(position);
        if !current || position.is_negative() || Self::past_end(position_ms, state.duration_ms) {
            return Ok(());
        }
        self.player.seek(position_ms).map(drop)
    }

    pub fn set_volume(&self, volume: f64) -> Result<(), AppError> {
        let level = MprisMetadataMapper::volume_level(volume);
        self.player.set_volume(level).map(drop)
    }

    pub fn set_shuffle(&self, shuffle: bool) -> Result<(), AppError> {
        self.player.set_shuffle(shuffle).map(drop)
    }

    /// A length of 0 is unknown, so nothing is past its end.
    fn past_end(position_ms: u64, duration_ms: u64) -> bool {
        duration_ms > 0 && position_ms > duration_ms
    }

    /// Sets the repeat mode in one player change; nothing when it is already set.
    pub fn set_loop_status(&self, loop_status: LoopStatus) -> Result<(), AppError> {
        let wanted = MprisMetadataMapper::repeat_mode(loop_status);
        if self.player.state()?.repeat == wanted {
            return Ok(());
        }
        self.player.set_repeat(wanted).map(drop)
    }
}
