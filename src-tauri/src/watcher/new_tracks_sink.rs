use crate::types::TrackId;

/// Receives the ids of tracks a watcher-requested scan added.
pub trait NewTracksSink: Send + Sync {
    fn push(&self, ids: Vec<TrackId>);

    /// Called on every watcher tick, so a sink that groups ids can close its group in time.
    fn tick(&self);
}

/// Drops them, until the announcer exists.
pub struct NoopNewTracksSink;

impl NewTracksSink for NoopNewTracksSink {
    fn push(&self, _ids: Vec<TrackId>) {}

    fn tick(&self) {}
}
