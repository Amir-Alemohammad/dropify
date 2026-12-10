use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use tracing::warn;

use super::watch_loop::{StartMode, WatchLoop};
use super::watch_message::WatchMessage;
use super::WatcherDeps;
use crate::constants::threads::FOLDER_WATCHER_THREAD_NAME;

/// Handle to the `folder-watcher` thread. The thread only reads the folder and asks the library
/// to rescan; it never touches playback (R96). Dropping the handle stops the thread.
pub struct FolderWatcher {
    control: Sender<WatchMessage>,
    thread: Option<JoinHandle<()>>,
}

impl FolderWatcher {
    /// Watches `folder` with OS events, falling back to polling or waiting as needed.
    pub fn start(folder: PathBuf, deps: WatcherDeps) -> Self {
        Self::spawn(folder, deps, StartMode::Native)
    }

    /// Starts in the polling fallback (tests drive it without exhausting inotify).
    pub fn start_polling(folder: PathBuf, deps: WatcherDeps) -> Self {
        Self::spawn(folder, deps, StartMode::Polling)
    }

    /// Stops the thread and waits for it, which includes a scan it has under way.
    pub fn stop(mut self) {
        self.shut_down();
    }

    fn spawn(folder: PathBuf, deps: WatcherDeps, mode: StartMode) -> Self {
        let (control, messages) = mpsc::channel();
        let events_in = control.clone();
        let watch_loop = WatchLoop::new(folder, deps, events_in, messages);
        let thread = thread::Builder::new()
            .name(FOLDER_WATCHER_THREAD_NAME.to_owned())
            .spawn(move || watch_loop.run(mode))
            .inspect_err(|error| warn!(%error, "cannot start the folder watcher thread"))
            .ok();
        Self { control, thread }
    }

    fn shut_down(&mut self) {
        let _ = self.control.send(WatchMessage::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for FolderWatcher {
    fn drop(&mut self) {
        self.shut_down();
    }
}
