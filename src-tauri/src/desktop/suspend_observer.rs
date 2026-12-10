use std::sync::Arc;

use super::{CoreObserver, SuspendInhibitor};
use crate::types::CoreEvent;

/// Drives `SuspendInhibitor` from the player and the settings. A `CoreEventHub` observer, so
/// the D-Bus calls run on its own thread, never on the player's or the UI's.
pub struct SuspendObserver {
    inhibitor: Arc<SuspendInhibitor>,
}

impl SuspendObserver {
    pub fn new(inhibitor: Arc<SuspendInhibitor>) -> Self {
        Self { inhibitor }
    }
}

impl CoreObserver for SuspendObserver {
    fn observe(&self, event: CoreEvent) {
        match event {
            CoreEvent::Player(state) => self.inhibitor.set_playing(state.playing),
            CoreEvent::SettingsChanged => self.inhibitor.settings_changed(),
            _ => {}
        }
    }
}
