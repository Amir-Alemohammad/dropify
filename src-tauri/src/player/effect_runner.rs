use crossbeam_channel::Sender;
use tracing::warn;

use super::changed_tracks_publisher::ChangedTracksPublisher;
use super::error_mark_writer::ErrorMarkWriter;
use super::play_history::PlayHistory;
use super::player_effects::PlayerEffects;
use crate::constants::events::{PLAYER_ERROR, PLAYER_POSITION, PLAYER_QUEUE, PLAYER_STATE};
use crate::events::EventEmitter;
use crate::types::{EngineCommand, PlayerPosition, TrackId};

/// Carries out a batch of effects: commands to the engine, plays and errors to the database,
/// events to the UI (a stored error or a recorded play also announces its track). Never runs with the player's state lock held.
pub(super) struct EffectRunner {
    engine: Sender<EngineCommand>,
    history: PlayHistory,
    error_marks: ErrorMarkWriter,
    publisher: ChangedTracksPublisher,
    events: EventEmitter,
}

impl EffectRunner {
    pub(super) fn new(
        engine: Sender<EngineCommand>,
        history: PlayHistory,
        error_marks: ErrorMarkWriter,
        publisher: ChangedTracksPublisher,
        events: EventEmitter,
    ) -> Self {
        Self {
            engine,
            history,
            error_marks,
            publisher,
            events,
        }
    }

    pub(super) fn apply(&self, effects: PlayerEffects) {
        self.command_engine(effects.engine);
        self.write_plays(&effects.plays);
        self.error_marks.write(&effects.error_marks);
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
        let recorded: Vec<TrackId> = plays
            .iter()
            .filter(|(id, completed)| self.record(*id, *completed))
            .map(|(id, _)| *id)
            .collect();
        self.publisher.publish(&recorded);
    }

    fn record(&self, id: TrackId, completed: bool) -> bool {
        self.history
            .record(id, completed)
            .inspect_err(|error| warn!(%error, track = id.0, "cannot record a play"))
            .is_ok()
    }
}
