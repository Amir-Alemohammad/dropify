use notify_debouncer_full::DebounceEventResult;

/// What the watcher thread is told.
pub enum WatchMessage {
    Events(DebounceEventResult),
    Stop,
}
