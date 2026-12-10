use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use tracing::warn;

use super::watch_loop::WatchLoop;
use super::watch_message::WatchMessage;
use super::WatcherDeps;
use crate::constants::threads::FOLDER_WATCHER_THREAD_NAME;
use crate::constants::watch::WATCH_ERROR_THREAD;
use crate::types::WatchStartMode;

/// Handle to the `folder-watcher` thread. The thread only reads the folder and asks the library
/// to rescan; it never touches playback (R96). Dropping the handle stops the thread.
pub struct FolderWatcher {
    control: Sender<WatchMessage>,
    thread: Option<JoinHandle<()>>,
}

impl FolderWatcher {
    /// Watches `folder` with OS events, falling back to polling or waiting as needed.
    pub fn start(folder: PathBuf, deps: WatcherDeps) -> Self {
        Self::spawn(folder, deps, WatchStartMode::Native)
    }

    /// Starts in the polling fallback (tests drive it without exhausting inotify).
    pub fn start_polling(folder: PathBuf, deps: WatcherDeps) -> Self {
        Self::spawn(folder, deps, WatchStartMode::Polling)
    }

    /// Stops the thread and waits for it, which includes a scan it has under way.
    pub fn stop(mut self) {
        let _ = self.control.send(WatchMessage::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    /// Delivers an error as if the OS watch had reported it later (tests drive the handler).
    pub fn report_watch_error(&self, error: notify::Error) {
        let _ = self.control.send(WatchMessage::Events(Err(vec![error])));
    }

    /// Tells the thread to stop and returns at once (app exit, R99): the thread ends by itself
    /// when its current scan, if any, is done.
    pub fn detach(self) {}

    fn spawn(folder: PathBuf, deps: WatcherDeps, mode: WatchStartMode) -> Self {
        let (control, messages) = mpsc::channel();
        let events_in = control.clone();
        let health = deps.health.clone();
        let library = deps.library.clone();
        let mut watch_loop = WatchLoop::new(folder, deps, events_in, messages);
        watch_loop.prepare(mode);
        let thread = thread::Builder::new()
            .name(FOLDER_WATCHER_THREAD_NAME.to_owned())
            .spawn(move || watch_loop.run())
            .inspect_err(|error| {
                warn!(%error, "cannot start the folder watcher thread");
                health.set_failed(WATCH_ERROR_THREAD);
                library.publish_folder_status();
            })
            .ok();
        Self { control, thread }
    }
}

/// Never blocks: the thread is told to stop and left to finish.
impl Drop for FolderWatcher {
    fn drop(&mut self) {
        let _ = self.control.send(WatchMessage::Stop);
    }
}
