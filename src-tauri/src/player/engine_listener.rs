use std::sync::Arc;
use std::thread;

use crossbeam_channel::Receiver;
use tracing::warn;

use super::engine_event_handler::EngineEventHandler;
use super::player_shared::PlayerShared;
use crate::constants::threads::PLAYER_EVENTS_THREAD_NAME;
use crate::types::EngineEvent;

/// The thread that drains the audio engine's events into the player, always: it never waits
/// on the engine, and takes the state lock only while an event's change is computed (R64).
/// Ends when the engine thread does.
pub(super) struct EngineListener {
    shared: Arc<PlayerShared>,
    events: Receiver<EngineEvent>,
}

impl EngineListener {
    pub(super) fn spawn(shared: Arc<PlayerShared>, events: Receiver<EngineEvent>) {
        let listener = Self { shared, events };
        let spawned = thread::Builder::new()
            .name(PLAYER_EVENTS_THREAD_NAME.to_owned())
            .spawn(move || listener.run());
        if let Err(error) = spawned {
            warn!(%error, "cannot start the player's event thread");
        }
    }

    fn run(self) {
        for event in self.events.iter() {
            let handled = self
                .shared
                .change(|session, effects| EngineEventHandler::handle(session, event, effects));
            if let Err(error) = handled {
                warn!(%error, "cannot follow the audio engine");
            }
        }
    }
}
