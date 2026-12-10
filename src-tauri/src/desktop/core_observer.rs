use crate::types::CoreEvent;

/// Follows core events from `CoreEventHub`. Each observer runs on its own thread, so a slow
/// or failing observer never holds up the player or another observer.
pub trait CoreObserver: Send + Sync {
    /// Runs first, on the observer's thread. Returning false stops the observer: its
    /// events are no longer sent.
    fn start(&self) -> bool {
        true
    }

    /// Runs on the observer's thread for each event, in the order they were emitted.
    fn observe(&self, event: CoreEvent);
}
