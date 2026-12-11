use super::player_effects::PlayerEffects;
use super::player_session::PlayerSession;
use crate::errors::AppError;
use crate::types::{LocatedTrack, PlayContext, PreviousAction, RepeatMode, TrackId};

/// Turns the owner's commands (FR-005-2) into changes of the session.
pub(super) struct PlayerControls;

impl PlayerControls {
    /// Plays `start` from a new context; a missing start plays the first present track after
    /// it.
    pub(super) fn play_context(
        session: &mut PlayerSession,
        context: PlayContext,
        start: TrackId,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.queue_mut().start(context, start);
        let track = session.settle(Some(start))?;
        Self::play_chosen(session, track, effects)
    }

    /// Clicking the current track's row: plays or pauses it, and from then on the track plays
    /// within that row's list. The song is not restarted. Without this, a list kept from an
    /// earlier search or session (for example one track only) stayed and Next had nothing.
    pub(super) fn toggle_in_context(
        session: &mut PlayerSession,
        context: PlayContext,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        let current = session.queue_mut().current();
        if let Some(current) = current.filter(|id| context.track_ids.contains(id)) {
            session.queue_mut().start(context, current);
            session.refresh_preload(effects)?;
        }
        Self::toggle_play(session, effects)
    }

    pub(super) fn toggle_play(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        if session.is_playing() {
            session.pause(effects);
            Ok(())
        } else {
            Self::play(session, effects)
        }
    }

    /// Plays from the held position; with nothing held, starts the first track of the queue.
    pub(super) fn play(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        if session.current_track().is_some() {
            return session.resume(effects);
        }
        let track = session.next_playable(false)?;
        Self::play_chosen(session, track, effects)
    }

    pub(super) fn next(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        let track = session.next_playable(false)?;
        Self::play_chosen(session, track, effects)
    }

    /// Restarts the held track after 3 s of play, otherwise goes back (FR-005-7).
    pub(super) fn previous(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        let position_ms = session.position_ms();
        let action = session.queue_mut().previous(position_ms);
        match action {
            PreviousAction::Restart => {
                session.seek(0, effects);
                Ok(())
            }
            PreviousAction::Go(id) => {
                let track = session.settle(Some(id))?;
                Self::play_chosen(session, track, effects)
            }
        }
    }

    pub(super) fn cycle_repeat(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        let repeat = match session.queue_mut().repeat() {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        };
        Self::set_repeat(session, repeat, effects)
    }

    pub(super) fn set_repeat(
        session: &mut PlayerSession,
        repeat: RepeatMode,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.queue_mut().set_repeat(repeat);
        effects.state_changed();
        session.refresh_preload(effects)
    }

    pub(super) fn set_shuffle(
        session: &mut PlayerSession,
        shuffle: bool,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.queue_mut().set_shuffle(shuffle);
        Self::queue_edited(session, effects)
    }

    pub(super) fn play_next(
        session: &mut PlayerSession,
        ids: &[TrackId],
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.queue_mut().play_next(ids);
        Self::queue_edited(session, effects)
    }

    pub(super) fn enqueue(
        session: &mut PlayerSession,
        ids: &[TrackId],
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.queue_mut().enqueue(ids);
        Self::queue_edited(session, effects)
    }

    pub(super) fn remove_up_next(
        session: &mut PlayerSession,
        index: usize,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session
            .queue_mut()
            .remove_up_next(index)
            .ok_or_else(|| Self::no_entry(index))?;
        Self::queue_edited(session, effects)
    }

    pub(super) fn move_up_next(
        session: &mut PlayerSession,
        from: usize,
        to: usize,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        if !session.queue_mut().move_up_next(from, to) {
            return Err(Self::no_entry(from.max(to)));
        }
        Self::queue_edited(session, effects)
    }

    pub(super) fn clear_up_next(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.queue_mut().clear_up_next();
        Self::queue_edited(session, effects)
    }

    /// Plays the entry at `index` of the queue as the UI lists it (up next, then the rest).
    pub(super) fn jump_to(
        session: &mut PlayerSession,
        index: usize,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        let id = session
            .queue_mut()
            .jump_to(index)
            .ok_or_else(|| Self::no_entry(index))?;
        let track = session.settle(Some(id))?;
        Self::play_chosen(session, track, effects)
    }

    /// Plays a file outside the library on its own; the queue waits.
    pub(super) fn play_external(
        session: &mut PlayerSession,
        track: LocatedTrack,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        Self::play_chosen(session, Some(track), effects)
    }

    /// Plays a track the owner picked, or stops when there is none.
    fn play_chosen(
        session: &mut PlayerSession,
        track: Option<LocatedTrack>,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        session.reset_failures();
        let Some(track) = track else {
            session.halt(effects);
            return Ok(());
        };
        session.set_playing(true, effects);
        session.load(track, 0, effects)
    }

    fn queue_edited(
        session: &mut PlayerSession,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        effects.queue_changed();
        session.refresh_preload(effects)
    }

    fn no_entry(index: usize) -> AppError {
        AppError::InvalidInput(format!("no queue entry at index {index}"))
    }
}
