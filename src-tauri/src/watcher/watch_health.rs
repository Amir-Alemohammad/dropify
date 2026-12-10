use std::sync::{Arc, Mutex, MutexGuard};

/// Whether the folder is being watched, and why not. Clones share one state: the watcher
/// writes it and the folder status reads it.
#[derive(Debug, Clone, Default)]
pub struct WatchHealth {
    state: Arc<Mutex<HealthState>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct HealthState {
    watching: bool,
    error: Option<String>,
}

impl WatchHealth {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_watching(&self) -> bool {
        self.lock().watching
    }

    pub fn error(&self) -> Option<String> {
        self.lock().error.clone()
    }

    /// Returns true when this changed the state.
    pub(super) fn set_watching(&self) -> bool {
        self.replace(HealthState {
            watching: true,
            error: None,
        })
    }

    /// Returns true when this changed the state.
    pub(super) fn set_failed(&self, error: &str) -> bool {
        self.replace(HealthState {
            watching: false,
            error: Some(error.to_owned()),
        })
    }

    /// Back to "not watching, no error" (the watcher stopped on purpose).
    pub(super) fn set_stopped(&self) -> bool {
        self.replace(HealthState::default())
    }

    fn replace(&self, next: HealthState) -> bool {
        let mut state = self.lock();
        let changed = *state != next;
        *state = next;
        changed
    }

    fn lock(&self) -> MutexGuard<'_, HealthState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
