use std::sync::Arc;

use tracing::warn;

use super::player_restorer::PlayerRestorer;
use super::player_session::PlayerSession;
use super::player_shared::PlayerShared;
use super::PlayerStateStore;
use crate::types::SavedSession;

/// Saves the player's session and restores it. The state lock is held only to copy the
/// session out or to apply it; the database is never touched under it (R64).
pub(super) struct SessionKeeper {
    shared: Arc<PlayerShared>,
    store: PlayerStateStore,
}

impl SessionKeeper {
    pub(super) fn new(shared: Arc<PlayerShared>, store: PlayerStateStore) -> Self {
        Self { shared, store }
    }

    /// The whole session (when a track is held), then the volume and mute on their own, so
    /// they are kept even with no track (R106). Called on quit.
    pub(super) fn save(&self) {
        self.write(self.shared.read(PlayerSession::saved_session));
        self.save_volume();
    }

    /// Only the volume and mute, keeping the saved track and queue (R106).
    pub(super) fn save_volume(&self) {
        let state = self.shared.read(PlayerSession::state);
        if let Err(error) = self.store.save_volume(state.volume, state.muted) {
            warn!(%error, "cannot save the volume");
        }
    }

    pub(super) fn save_if_playing(&self) {
        self.write(self.shared.read(|session| {
            session
                .is_playing()
                .then(|| session.saved_session())
                .flatten()
        }));
    }

    fn write(&self, session: Option<SavedSession>) {
        let Some(session) = session else {
            return;
        };
        if let Err(error) = self.store.save(&session) {
            warn!(%error, "cannot save the player session");
        }
    }

    pub(super) fn restore(&self) {
        let Some(saved) = self.store.load() else {
            return;
        };
        let restored = self
            .shared
            .change(|session, effects| PlayerRestorer::restore(session, saved, effects));
        if let Err(error) = restored {
            warn!(%error, "cannot restore the saved player session");
        }
    }
}
