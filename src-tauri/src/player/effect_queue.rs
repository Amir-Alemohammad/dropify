use std::collections::VecDeque;

use super::player_effects::PlayerEffects;

/// Effects waiting to be carried out, in the order their changes were made. One thread at a
/// time carries them out, so the engine and the UI see the changes in that order even when
/// several threads change the player at once.
#[derive(Debug, Default)]
pub(super) struct EffectQueue {
    waiting: VecDeque<(u64, PlayerEffects)>,
    last_ticket: u64,
    last_applied: u64,
    applying: bool,
}

impl EffectQueue {
    /// Queues a batch; returns its ticket.
    pub(super) fn push(&mut self, effects: PlayerEffects) -> u64 {
        self.last_ticket += 1;
        self.waiting.push_back((self.last_ticket, effects));
        self.last_ticket
    }

    /// True while some thread is carrying batches out.
    pub(super) fn is_applying(&self) -> bool {
        self.applying
    }

    /// The next batch for the thread that carries them out, which becomes (or stays) that
    /// thread; `None` when all are done, and the thread steps down.
    pub(super) fn next_batch(&mut self) -> Option<(u64, PlayerEffects)> {
        let batch = self.waiting.pop_front();
        self.applying = batch.is_some();
        batch
    }

    pub(super) fn mark_applied(&mut self, ticket: u64) {
        self.last_applied = ticket;
    }

    pub(super) fn is_applied(&self, ticket: u64) -> bool {
        self.last_applied >= ticket
    }
}
