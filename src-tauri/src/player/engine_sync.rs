/// What the player knows of the audio engine: whether it holds the player's track, and how
/// many loads it has not acknowledged yet. Events from before the last load are about an older
/// track and are dropped.
#[derive(Debug, Default)]
pub(super) struct EngineSync {
    loaded: bool,
    unacknowledged: u32,
}

impl EngineSync {
    pub(super) fn load_sent(&mut self) {
        self.loaded = true;
        self.unacknowledged += 1;
    }

    /// The engine took one of the loads sent.
    pub(super) fn acknowledge(&mut self) {
        self.unacknowledged = self.unacknowledged.saturating_sub(1);
    }

    /// The engine dropped the track: it finished, failed or was stopped.
    pub(super) fn unload(&mut self) {
        self.loaded = false;
    }

    /// The engine holds the player's track, or will once it takes the load sent.
    pub(super) fn has_track(&self) -> bool {
        self.loaded
    }

    /// True when an engine event is about the track the player loaded last.
    pub(super) fn is_current(&self) -> bool {
        self.loaded && self.unacknowledged == 0
    }
}
