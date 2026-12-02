use std::sync::Arc;

use crate::events::EventEmitter;
use crate::paths::AppPaths;
use crate::settings::SettingsStore;

/// Shared state managed by Tauri. Grows as services are added.
#[derive(Debug, Clone)]
pub struct AppState {
    pub paths: AppPaths,
    pub settings: Arc<SettingsStore>,
    pub events: Arc<EventEmitter>,
}

impl AppState {
    pub fn new(paths: AppPaths, settings: SettingsStore, events: EventEmitter) -> Self {
        Self {
            paths,
            settings: Arc::new(settings),
            events: Arc::new(events),
        }
    }
}
