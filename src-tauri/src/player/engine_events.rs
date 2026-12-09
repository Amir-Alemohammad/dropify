use crossbeam_channel::{Sender, TrySendError};

use crate::types::EngineEvent;

/// The engine's side of the event channel. The channel is bounded: when the player falls
/// behind, position updates are dropped (the next one supersedes them) and every other event
/// waits for room.
pub(super) struct EngineEvents {
    sender: Sender<EngineEvent>,
}

impl EngineEvents {
    pub(super) fn new(sender: Sender<EngineEvent>) -> Self {
        Self { sender }
    }

    /// Nobody listening means the player is gone; the engine ends on its own at `Shutdown` or
    /// when the command channel closes.
    pub(super) fn send(&self, event: EngineEvent) {
        if matches!(event, EngineEvent::Position(_)) {
            if let Err(TrySendError::Full(_)) = self.sender.try_send(event) {
                tracing::debug!("the player is behind; a position update was dropped");
            }
        } else {
            let _ = self.sender.send(event);
        }
    }
}
