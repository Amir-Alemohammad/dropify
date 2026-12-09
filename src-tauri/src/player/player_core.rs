use super::effect_queue::EffectQueue;
use super::player_session::PlayerSession;

/// What the player's state lock guards: the session, and the effects of its changes waiting
/// to be carried out in order.
pub(super) struct PlayerCore {
    pub(super) session: PlayerSession,
    pub(super) effects: EffectQueue,
}

impl PlayerCore {
    pub(super) fn new(session: PlayerSession) -> Self {
        Self {
            session,
            effects: EffectQueue::default(),
        }
    }
}
