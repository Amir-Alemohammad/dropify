use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tracing::warn;

use super::SuspendBackend;
use crate::constants::suspend::SHUT_DOWN_WAIT_MS;
use crate::settings::SettingsStore;
use crate::types::InhibitState;

/// Keeps the computer from suspending while music plays and `inhibit_suspend` is on
/// (FR-009-12). It inhibits once when that starts and releases when it stops: on pause, when
/// the setting goes off, on quit and when dropped. A failed inhibition is logged and tried
/// again the next time playback starts.
pub struct SuspendInhibitor {
    backend: Arc<dyn SuspendBackend>,
    settings: Arc<SettingsStore>,
    state: Mutex<InhibitState>,
}

impl SuspendInhibitor {
    pub fn new(backend: Arc<dyn SuspendBackend>, settings: Arc<SettingsStore>) -> Self {
        Self {
            backend,
            settings,
            state: Mutex::new(InhibitState::default()),
        }
    }

    pub fn set_playing(&self, playing: bool) {
        let mut state = self.lock();
        state.playing = playing;
        self.reconcile(&mut state);
    }

    /// Follows the setting, read here rather than from a listener's snapshot (R112).
    pub fn settings_changed(&self) {
        self.reconcile(&mut self.lock());
    }

    /// Releases for good: the app is quitting. The release runs on its own thread and quit
    /// waits for it at most `SHUT_DOWN_WAIT_MS`, because the lock may be held by a D-Bus call
    /// that does not answer. If it is still running then, it ends with the process, and the
    /// session manager drops the inhibition when the connection closes.
    pub fn shut_down(self: &Arc<Self>) {
        let (done, finished) = mpsc::channel();
        let inhibitor = Arc::clone(self);
        thread::spawn(move || {
            inhibitor.close();
            let _ = done.send(());
        });
        let _ = finished.recv_timeout(Duration::from_millis(SHUT_DOWN_WAIT_MS));
    }

    fn close(&self) {
        let mut state = self.lock();
        state.closed = true;
        self.reconcile(&mut state);
    }

    /// Acts only when the decision changes, so player states while playing do nothing.
    fn reconcile(&self, state: &mut InhibitState) {
        let wanted = !state.closed && state.playing && self.settings.get().inhibit_suspend;
        if wanted == state.wanted {
            return;
        }
        state.wanted = wanted;
        if wanted {
            self.acquire(state);
        } else {
            self.release(state);
        }
    }

    fn acquire(&self, state: &mut InhibitState) {
        match self.backend.inhibit() {
            Ok(handle) => state.handle = Some(handle),
            Err(error) => warn!(%error, "cannot keep the computer awake while playing"),
        }
    }

    fn release(&self, state: &mut InhibitState) {
        if let Some(handle) = state.handle.take() {
            self.backend.release(handle);
        }
    }

    fn lock(&self) -> MutexGuard<'_, InhibitState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for SuspendInhibitor {
    fn drop(&mut self) {
        let mut state = self.lock();
        self.release(&mut state);
    }
}
