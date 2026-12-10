use std::sync::Arc;

use mpris_server::{Server, Signal};
use tracing::warn;

use super::mpris_event::MprisEvent;
use super::{
    MprisInterface, MprisMetadataMapper, MprisPropertyCache, MprisStateView, SeekDetector,
    TrackLookup,
};
use crate::types::{LibraryChanged, PlayerState};

/// Tells MPRIS clients what changed: `PropertiesChanged` for the player properties that
/// differ from the last ones sent, and `Seeked` when the position jumps.
pub struct MprisPublisher {
    server: Server<MprisInterface>,
    tracks: Arc<dyn TrackLookup>,
    cache: MprisPropertyCache,
    seeks: SeekDetector,
    last: Option<PlayerState>,
}

impl MprisPublisher {
    /// `initial` is the player state when the server started; clients read it themselves,
    /// so it is only remembered, not sent.
    pub fn new(
        server: Server<MprisInterface>,
        tracks: Arc<dyn TrackLookup>,
        initial: Option<PlayerState>,
    ) -> Self {
        let mut publisher = Self {
            server,
            tracks,
            cache: MprisPropertyCache::new(),
            seeks: SeekDetector::new(),
            last: None,
        };
        if let Some(state) = initial {
            publisher.seeks.state(&state);
            publisher.cache.changes(publisher.properties(&state));
            publisher.last = Some(state);
        }
        publisher
    }

    pub async fn handle(&mut self, event: MprisEvent) {
        match event {
            MprisEvent::Player(state) => self.player_changed(state).await,
            MprisEvent::Position(position_ms) => self.seeks.position(position_ms),
            MprisEvent::Library(change) => self.library_changed(&change).await,
        }
    }

    async fn player_changed(&mut self, state: PlayerState) {
        let seeked = self.seeks.state(&state);
        self.publish(&state).await;
        if let Some(position_ms) = seeked {
            self.seeked(position_ms).await;
        }
        self.last = Some(state);
    }

    /// A tag edit of the loaded track changes its metadata.
    async fn library_changed(&mut self, change: &LibraryChanged) {
        let Some(state) = self.last.clone() else {
            return;
        };
        if state.current.is_some_and(|id| change.touches(id)) {
            self.publish(&state).await;
        }
    }

    async fn publish(&mut self, state: &PlayerState) {
        let changed = self.cache.changes(self.properties(state));
        if changed.is_empty() {
            return;
        }
        if let Err(error) = self.server.properties_changed(changed).await {
            warn!(%error, "cannot signal the MPRIS property changes");
        }
    }

    async fn seeked(&self, position_ms: u64) {
        let position = MprisMetadataMapper::time(position_ms);
        if let Err(error) = self.server.emit(Signal::Seeked { position }).await {
            warn!(%error, "cannot signal the MPRIS seek");
        }
    }

    fn properties(&self, state: &PlayerState) -> Vec<mpris_server::Property> {
        let track = state.current.and_then(|id| self.tracks.find(id));
        MprisStateView::properties(state, track.as_ref())
    }
}
