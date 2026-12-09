use std::sync::Arc;
use std::thread;
use std::time::Instant;

use crossbeam_channel::{select, Receiver, Sender};
use tracing::warn;

use super::session_keeper::SessionKeeper;
use crate::constants::threads::SESSION_AUTOSAVE_THREAD_NAME;

/// A thread that saves a playing session at each tick, as insurance against a crash. It ends
/// when the returned sender is dropped or the ticks stop.
pub(super) struct SessionAutosave;

impl SessionAutosave {
    pub(super) fn spawn(keeper: Arc<SessionKeeper>, ticks: Receiver<Instant>) -> Sender<()> {
        let (stop, stopped) = crossbeam_channel::bounded::<()>(0);
        let spawned = thread::Builder::new()
            .name(SESSION_AUTOSAVE_THREAD_NAME.to_owned())
            .spawn(move || Self::run(&keeper, &ticks, &stopped));
        if let Err(error) = spawned {
            warn!(%error, "cannot start the session autosave thread");
        }
        stop
    }

    fn run(keeper: &SessionKeeper, ticks: &Receiver<Instant>, stopped: &Receiver<()>) {
        loop {
            select! {
                recv(ticks) -> tick => {
                    if tick.is_err() {
                        return;
                    }
                    keeper.save_if_playing();
                }
                recv(stopped) -> _ => return,
            }
        }
    }
}
