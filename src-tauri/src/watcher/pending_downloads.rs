use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Paths the settler still holds. Clones share one set, so the scanner can read what the
/// watcher writes.
#[derive(Debug, Clone, Default)]
pub struct PendingDownloads {
    paths: Arc<Mutex<HashSet<PathBuf>>>,
}

impl PendingDownloads {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.lock().contains(path)
    }

    pub fn snapshot(&self) -> HashSet<PathBuf> {
        self.lock().clone()
    }

    pub(super) fn insert(&self, path: &Path) {
        self.lock().insert(path.to_path_buf());
    }

    pub(super) fn remove(&self, path: &Path) {
        self.lock().remove(path);
    }

    pub(super) fn clear(&self) {
        self.lock().clear();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashSet<PathBuf>> {
        self.paths.lock().unwrap_or_else(|e| e.into_inner())
    }
}
