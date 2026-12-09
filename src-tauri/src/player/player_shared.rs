use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use super::effect_runner::EffectRunner;
use super::player_core::PlayerCore;
use super::player_effects::PlayerEffects;
use super::player_session::PlayerSession;

/// The player's state behind one lock, shared by the command threads and the engine
/// listener. The lock is held only while a change is computed; its effects (engine commands,
/// database writes, events) are carried out after it is released, in the order the changes
/// were made, and before the call that made a change returns.
pub(super) struct PlayerShared {
    core: Mutex<PlayerCore>,
    /// Signalled each time a batch of effects has been carried out.
    applied: Condvar,
    runner: EffectRunner,
}

impl PlayerShared {
    pub(super) fn new(session: PlayerSession, runner: EffectRunner) -> Self {
        Self {
            core: Mutex::new(PlayerCore::new(session)),
            applied: Condvar::new(),
            runner,
        }
    }

    /// Runs `change` on the session, then carries out the effects it recorded.
    pub(super) fn change<R>(
        &self,
        change: impl FnOnce(&mut PlayerSession, &mut PlayerEffects) -> R,
    ) -> R {
        let mut core = self.lock();
        let mut effects = PlayerEffects::default();
        let result = change(&mut core.session, &mut effects);
        core.session.publish(&mut effects);
        let ticket = core.effects.push(effects);
        self.deliver(core, ticket);
        result
    }

    pub(super) fn read<R>(&self, read: impl FnOnce(&PlayerSession) -> R) -> R {
        read(&self.lock().session)
    }

    /// Carries out waiting batches in order, unless another thread already does; then waits
    /// for it to reach `ticket`. The lock is released around each batch and while waiting.
    fn deliver<'a>(&'a self, mut core: MutexGuard<'a, PlayerCore>, ticket: u64) {
        if core.effects.is_applying() {
            while !core.effects.is_applied(ticket) {
                core = self
                    .applied
                    .wait(core)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            return;
        }
        while let Some((done, batch)) = core.effects.next_batch() {
            drop(core);
            self.runner.apply(batch);
            core = self.lock();
            core.effects.mark_applied(done);
            self.applied.notify_all();
        }
    }

    fn lock(&self) -> MutexGuard<'_, PlayerCore> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
