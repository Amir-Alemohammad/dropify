use crate::types::CoreEvent;

/// Follows core events from `CoreEventHub`. Each observer runs on its own thread, so a slow
/// or failing observer never holds up the player or another observer.
pub trait CoreObserver: Send + Sync {
    /// Runs first, on the observer's thread. Returning false stops the observer: its
    /// events are no longer sent.
    fn start(&self) -> bool {
        true
    }

    /// Runs on the observer's thread for each event, in the order the hub queued them. The
    /// hub queues events as its callers deliver them, so events sent from different threads
    /// at the same time have no fixed order.
    fn observe(&self, event: CoreEvent);
}
