use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, TryLockError};

use super::{FolderWatcher, WatcherDeps};

/// The folder a running watcher follows.
struct Running {
    folder: PathBuf,
    watcher: FolderWatcher,
}

/// Owns the running folder watcher: starts it, stops it and restarts it on another folder.
pub struct FolderWatchController {
    deps: WatcherDeps,
    running: Mutex<Option<Running>>,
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
        let watcher = FolderWatcher::start(folder.clone(), self.deps.clone());
        *running = Some(Running { folder, watcher });
    }

    /// Stops the watcher and waits for its thread.
    pub fn stop(&self) {
        Self::stop_running(&mut self.lock());
    }

    /// Signals the watcher to stop without waiting for it: the app is exiting (R99). It does
    /// not wait for the controller either: a restart in progress may be joining a busy thread.
    pub fn shutdown(&self) {
        let taken = match self.running.try_lock() {
            Ok(mut running) => running.take(),
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner().take(),
            Err(TryLockError::WouldBlock) => None,
        };
        if let Some(running) = taken {
            running.watcher.detach();
        }
    }

    /// Watches `folder` from scratch, e.g. after the owner chose it or pressed Retry.
    pub fn restart(&self, folder: PathBuf) {
        self.start(folder);
    }

    /// The folder the running watcher follows.
    pub fn watched_folder(&self) -> Option<PathBuf> {
        self.lock().as_ref().map(|running| running.folder.clone())
    }

    /// True when a watcher runs on `folder`.
    pub fn is_watching(&self, folder: &Path) -> bool {
        self.watched_folder().as_deref() == Some(folder)
    }

    fn stop_running(running: &mut Option<Running>) {
        if let Some(running) = running.take() {
            running.watcher.stop();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Running>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }
}
