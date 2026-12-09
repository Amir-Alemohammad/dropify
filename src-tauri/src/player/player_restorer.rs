use super::player_effects::PlayerEffects;
use super::player_session::PlayerSession;
use crate::constants::limits::PLAYER_VOLUME_MAX;
use crate::errors::AppError;
use crate::types::{LocatedTrack, SavedSession, TrackId};

/// Puts a saved session back: the queue and settings as saved, the saved track held paused at
/// its position. A track that is gone is replaced by the next present one, from the start
/// (FR-005-13, FR-005-16). Playback never starts by itself.
pub(super) struct PlayerRestorer;

impl PlayerRestorer {
    pub(super) fn restore(
        session: &mut PlayerSession,
        saved: SavedSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.restore_volume(saved.volume.min(PLAYER_VOLUME_MAX), saved.muted, effects)?;
        let Some(id) = saved.current_track_id else {
            return Ok(());
        };
        let position_ms = saved.position_ms;
        session.queue_mut().restore(saved);
        match session.settle(Some(id))? {
            Some(track) => {
                let start_ms = Self::start_ms(&track, id, position_ms);
                session.hold(track, start_ms, effects);
            }
            None => {
                session.queue_mut().clear();
                effects.queue_changed();
            }
        }
        Ok(())
    }

    /// The saved position, unless another track took the saved one's place or the position
    /// is not inside the track.
    fn start_ms(track: &LocatedTrack, saved_id: TrackId, position_ms: u64) -> u64 {
        let same_track = track.id == Some(saved_id);
        if same_track && position_ms < track.duration_ms {
            position_ms
        } else {
            0
        }
    }
}
