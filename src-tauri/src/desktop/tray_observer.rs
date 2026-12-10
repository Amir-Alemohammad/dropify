use std::sync::Arc;

use super::{CoreObserver, TrayMenu};
use crate::types::CoreEvent;

/// Keeps the tray's Play/Pause text in step with the player. A `CoreEventHub` observer, so
/// the label follows the core with no WebView.
pub struct TrayObserver {
    tray: Arc<TrayMenu>,
}

impl TrayObserver {
    pub fn new(tray: Arc<TrayMenu>) -> Self {
        Self { tray }
    }
}

impl CoreObserver for TrayObserver {
    fn observe(&self, event: CoreEvent) {
        if let CoreEvent::Player(state) = event {
            self.tray.set_playing(state.playing);
        }
    }
}
