use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use super::{FolderWatcher, WatcherDeps};

/// Owns the running folder watcher: starts it, stops it and restarts it on another folder.
pub struct FolderWatchController {
    deps: WatcherDeps,
    running: Mutex<Option<FolderWatcher>>,
}

impl FolderWatchController {
    pub fn new(deps: WatcherDeps) -> Self {
        Self {
            deps,
            running: Mutex::new(None),
        }
    }

    /// Watches `folder`, replacing any watch already running.
    pub fn start(&self, folder: PathBuf) {
        let mut running = self.lock();
        Self::stop_running(&mut running);
        *running = Some(FolderWatcher::start(folder, self.deps.clone()));
    }

    /// Stops the watcher and waits for its thread.
    pub fn stop(&self) {
        Self::stop_running(&mut self.lock());
    }

    /// Signals the watcher to stop without waiting for it: the app is exiting (R99).
    pub fn shutdown(&self) {
        if let Some(watcher) = self.lock().take() {
            watcher.detach();
        }
    }

    /// Watches `folder` from scratch, e.g. after the owner chose it or pressed Retry.
    pub fn restart(&self, folder: PathBuf) {
        self.start(folder);
    }

    fn stop_running(running: &mut Option<FolderWatcher>) {
        if let Some(watcher) = running.take() {
            watcher.stop();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<FolderWatcher>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }
}
