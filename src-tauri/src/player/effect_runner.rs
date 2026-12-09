use crossbeam_channel::Sender;
use tracing::warn;

use super::play_history::PlayHistory;
use super::player_effects::PlayerEffects;
use crate::constants::events::{PLAYER_ERROR, PLAYER_POSITION, PLAYER_QUEUE, PLAYER_STATE};
use crate::events::EventEmitter;
use crate::library::TrackRepository;
use crate::types::{EngineCommand, PlayerPosition, TrackId};

/// Carries out a batch of effects: commands to the engine, plays and errors to the database,
/// events to the UI. Never runs with the player's state lock held.
pub(super) struct EffectRunner {
    engine: Sender<EngineCommand>,
    history: PlayHistory,
    tracks: TrackRepository,
    events: EventEmitter,
}

impl EffectRunner {
    pub(super) fn new(
        engine: Sender<EngineCommand>,
        history: PlayHistory,
        tracks: TrackRepository,
        events: EventEmitter,
    ) -> Self {
        Self {
            engine,
            history,
            tracks,
            events,
        }
    }

    pub(super) fn apply(&self, effects: PlayerEffects) {
        self.command_engine(effects.engine);
        self.write_plays(&effects.plays);
        self.write_error_marks(&effects.error_marks);
        if let Some(error) = &effects.error {
            self.events.emit(PLAYER_ERROR, error);
        }
        if let Some(state) = &effects.state {
            self.events.emit(PLAYER_STATE, state);
        }
        if let Some(queue) = &effects.queue {
            self.events.emit(PLAYER_QUEUE, queue);
        }
        if let Some(position_ms) = effects.position_ms {
            self.events
                .emit(PLAYER_POSITION, &PlayerPosition { position_ms });
        }
    }

    /// The command channel is unbounded, so sending never waits.
    fn command_engine(&self, commands: Vec<EngineCommand>) {
        for command in commands {
            if self.engine.send(command).is_err() {
                warn!("the audio engine has stopped; a player command was dropped");
            }
        }
    }

    fn write_plays(&self, plays: &[(TrackId, bool)]) {
        for (id, completed) in plays {
            if let Err(error) = self.history.record(*id, *completed) {
                warn!(%error, track = id.0, "cannot record a play");
            }
        }
    }

    fn write_error_marks(&self, marks: &[(TrackId, Option<String>)]) {
        for (id, reason) in marks {
            if let Err(error) = self.tracks.set_last_error(*id, reason.as_deref()) {
                warn!(%error, track = id.0, "cannot store the track's play error");
            }
        }
    }
}
