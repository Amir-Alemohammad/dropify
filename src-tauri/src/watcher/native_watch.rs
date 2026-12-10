use std::path::Path;
use std::sync::mpsc::Sender;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{new_debouncer, Debouncer, RecommendedCache};

use super::watch_message::WatchMessage;
use super::WatchFailure;

/// The OS watch on the folder. Events are debounced and sent to the watcher thread; dropping
/// this stops watching.
pub struct NativeWatch {
    _debouncer: Debouncer<RecommendedWatcher, RecommendedCache>,
}

impl NativeWatch {
    pub fn start(
        folder: &Path,
        debounce: std::time::Duration,
        events: Sender<WatchMessage>,
    ) -> Result<Self, WatchFailure> {
        let mut debouncer = new_debouncer(debounce, None, move |result| {
            let _ = events.send(WatchMessage::Events(result));
        })?;
        debouncer.watch(folder, RecursiveMode::Recursive)?;
        Ok(Self {
            _debouncer: debouncer,
        })
    }
}
