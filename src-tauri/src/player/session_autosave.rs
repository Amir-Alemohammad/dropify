use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, Sender};
use tracing::warn;

use super::session_keeper::SessionKeeper;
use crate::constants::threads::SESSION_AUTOSAVE_THREAD_NAME;

/// A thread that saves a playing session every `interval`, as insurance against a crash.
/// It ends when the returned sender is dropped.
pub(super) struct SessionAutosave;

impl SessionAutosave {
    pub(super) fn spawn(keeper: Arc<SessionKeeper>, interval: Duration) -> Sender<()> {
        let (stop, stopped) = crossbeam_channel::bounded::<()>(0);
        let spawned = thread::Builder::new()
            .name(SESSION_AUTOSAVE_THREAD_NAME.to_owned())
            .spawn(move || {
                while stopped.recv_timeout(interval) == Err(RecvTimeoutError::Timeout) {
                    keeper.save_if_playing();
                }
            });
        if let Err(error) = spawned {
            warn!(%error, "cannot start the session autosave thread");
        }
        stop
    }
}
