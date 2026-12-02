use std::sync::Arc;

use crate::paths::AppPaths;
use crate::settings::SettingsStore;

/// Shared state managed by Tauri. Grows as services are added.
#[derive(Debug, Clone)]
pub struct AppState {
    pub paths: AppPaths,
    pub settings: Arc<SettingsStore>,
}

impl AppState {
    pub fn new(paths: AppPaths, settings: SettingsStore) -> Self {
        Self {
            paths,
            settings: Arc::new(settings),
        }
    }
}
