use crate::types::{EngineCommand, PlayerError, PlayerState, QueueSnapshot, TrackId};

/// What one change of the player asks of the world. Collected while the state lock is held,
/// carried out in order after it is released: engine commands, database writes, then events.
#[derive(Debug, Default)]
pub(super) struct PlayerEffects {
    pub(super) engine: Vec<EngineCommand>,
    /// `(track, completed)` plays to record.
    pub(super) plays: Vec<(TrackId, bool)>,
    /// Stored play errors to set (`Some`) or clear (`None`).
    pub(super) error_marks: Vec<(TrackId, Option<String>)>,
    pub(super) error: Option<PlayerError>,
    pub(super) state: Option<PlayerState>,
    pub(super) queue: Option<QueueSnapshot>,
    pub(super) position_ms: Option<u64>,
    state_changed: bool,
    queue_changed: bool,
}

impl PlayerEffects {
    pub(super) fn command(&mut self, command: EngineCommand) {
        self.engine.push(command);
    }

    pub(super) fn record_play(&mut self, play: Option<(TrackId, bool)>) {
        self.plays.extend(play);
    }

    pub(super) fn mark_error(&mut self, id: TrackId, reason: Option<String>) {
        self.error_marks.push((id, reason));
    }

    pub(super) fn report_error(&mut self, error: PlayerError) {
        self.error = Some(error);
    }

    pub(super) fn report_position(&mut self, position_ms: u64) {
        self.position_ms = Some(position_ms);
    }

    /// Something shown in `player:state` changed.
    pub(super) fn state_changed(&mut self) {
        self.state_changed = true;
    }

    /// The queue changed; so does the state, which names the current track.
    pub(super) fn queue_changed(&mut self) {
        self.queue_changed = true;
        self.state_changed = true;
    }

    /// Takes the snapshots to send for what changed, at the moment the change is complete.
    pub(super) fn publish(
        &mut self,
        state: impl FnOnce() -> PlayerState,
        queue: impl FnOnce() -> QueueSnapshot,
    ) {
        if self.state_changed {
            self.state = Some(state());
        }
        if self.queue_changed {
            self.queue = Some(queue());
        }
    }
}
