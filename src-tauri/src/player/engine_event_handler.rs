use std::path::PathBuf;

use tracing::warn;

use super::play_failure::PlayFailure;
use super::player_effects::PlayerEffects;
use super::player_session::PlayerSession;
use crate::errors::AppError;
use crate::types::{EngineEvent, PlayerError};

/// Turns what the audio engine reports into changes of the session. Events from before the
/// engine took the player's last load are about an older track and are dropped.
pub(super) struct EngineEventHandler;

impl EngineEventHandler {
    pub(super) fn handle(
        session: &mut PlayerSession,
        event: EngineEvent,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        match event {
            EngineEvent::Loaded => session.engine_acknowledged_load(),
            _ if !session.hears_engine() => {}
            EngineEvent::Position(position_ms) => session.hear(position_ms, effects),
            EngineEvent::NextStarted(path) => Self::next_started(session, path, effects)?,
            EngineEvent::Finished => Self::finished(session, effects)?,
            EngineEvent::Error(error) => Self::failed(session, error, effects)?,
            EngineEvent::DeviceLost => session.set_playing(false, effects),
        }
        Ok(())
    }

    /// The engine moved on to the queued track by itself. The queue moves with it; when it
    /// expects another track (it changed in the meantime), that one is loaded instead.
    fn next_started(
        session: &mut PlayerSession,
        path: PathBuf,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.played_through(effects);
        match session.next_playable(true)? {
            Some(track) if track.path == path => session.take_over(track, effects),
            Some(track) => session.load(track, 0, effects),
            None => {
                session.halt(effects);
                Ok(())
            }
        }
    }

    /// The track ended and the engine is idle: play what follows, or stop at the end.
    fn finished(session: &mut PlayerSession, effects: &mut PlayerEffects) -> Result<(), AppError> {
        session.engine_stopped();
        session.played_through(effects);
        if session.is_external() {
            session.release_external();
            session.stop(effects);
            return Ok(());
        }
        Self::advance(session, true, effects)
    }

    /// The track could not be played: say so, mark it, and move on, unless too many failed
    /// in a row (FR-005-12). A track whose file is gone is skipped quietly instead (FR-005-13).
    fn failed(
        session: &mut PlayerSession,
        error: AppError,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.engine_stopped();
        if session.drop_vanished_current()? {
            return Self::advance(session, false, effects);
        }
        Self::report(session, &error, effects);
        let too_many = session.count_failure();
        if too_many || session.is_external() {
            session.release_external();
            session.stop(effects);
            return Ok(());
        }
        Self::advance(session, false, effects)
    }

    fn advance(
        session: &mut PlayerSession,
        auto: bool,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        match session.next_playable(auto)? {
            Some(track) => session.load(track, 0, effects),
            None => {
                session.end_play(effects);
                session.stop(effects);
                Ok(())
            }
        }
    }

    /// "Couldn't play <title>: <reason>" for the UI; the reason is stored on the track.
    fn report(session: &PlayerSession, error: &AppError, effects: &mut PlayerEffects) {
        let Some(track) = session.current_track() else {
            return;
        };
        warn!(%error, path = %track.path.display(), "a track failed to play");
        let reason = PlayFailure::reason(error);
        effects.report_error(PlayerError {
            track_id: track.id,
            message: PlayFailure::message(&track.title, &reason),
        });
        if let Some(id) = track.id {
            effects.mark_error(id, Some(reason));
        }
    }
}
