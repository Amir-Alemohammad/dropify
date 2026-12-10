use std::sync::Arc;
use std::thread;
use std::time::Instant;

use crossbeam_channel::{select, Receiver, Sender};
use tracing::warn;

use super::save_debounce::SaveDebounce;
use super::session_keeper::SessionKeeper;
use crate::constants::threads::VOLUME_SAVE_THREAD_NAME;
use crate::constants::timing::VOLUME_SAVE_DELAY_TICKS;

/// A thread that saves the volume and mute a short while after the last change, playing or not
/// and with or without a track, so the level survives a shutdown (R105, R106). Each `()` sent on the returned sender is a
/// change; the thread ends when that sender is dropped or the ticks stop.
pub(super) struct VolumeSaver {
    keeper: Arc<SessionKeeper>,
    changes: Receiver<()>,
    debounce: SaveDebounce,
}

impl VolumeSaver {
    pub(super) fn spawn(keeper: Arc<SessionKeeper>, ticks: Receiver<Instant>) -> Sender<()> {
        let (changed, changes) = crossbeam_channel::unbounded();
        let mut saver = Self {
            keeper,
            changes,
            debounce: SaveDebounce::new(VOLUME_SAVE_DELAY_TICKS),
        };
        let spawned = thread::Builder::new()
            .name(VOLUME_SAVE_THREAD_NAME.to_owned())
            .spawn(move || saver.run(&ticks));
        if let Err(error) = spawned {
            warn!(%error, "cannot start the volume save thread");
        }
        changed
    }

    fn run(&mut self, ticks: &Receiver<Instant>) {
        loop {
            select! {
                recv(self.changes) -> change => {
                    if change.is_err() {
                        return;
                    }
                    self.debounce.changed();
                }
                recv(ticks) -> tick => {
                    if tick.is_err() || !self.take_changes() {
                        return;
                    }
                    if self.debounce.tick() {
                        self.keeper.save_volume();
                    }
                }
            }
        }
    }

    /// Counts the changes already sent before a tick, so a change always restarts the wait
    /// before that tick is counted. False when the change sender is gone.
    fn take_changes(&mut self) -> bool {
        loop {
            match self.changes.try_recv() {
                Ok(()) => self.debounce.changed(),
                Err(crossbeam_channel::TryRecvError::Empty) => return true,
                Err(crossbeam_channel::TryRecvError::Disconnected) => return false,
            }
        }
    }
}
