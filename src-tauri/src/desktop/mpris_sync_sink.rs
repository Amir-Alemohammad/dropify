use std::sync::{Arc, Mutex, PoisonError};

use super::{CoreObserver, MprisApp, MprisBridge, MprisPlayer, MprisPublisher, TrackLookup};
use crate::types::CoreEvent;

/// Keeps MPRIS clients in step with the player. A `CoreEventHub` observer: it exports the
/// player when its thread starts and then signals each change, with no WebView needed.
pub struct MprisSyncSink {
    player: Arc<dyn MprisPlayer>,
    tracks: Arc<dyn TrackLookup>,
    app: Arc<dyn MprisApp>,
    /// Set by [`CoreObserver::start`] once the player is on the bus.
    publisher: Mutex<Option<MprisPublisher>>,
}

impl MprisSyncSink {
    pub fn new(
        player: Arc<dyn MprisPlayer>,
        tracks: Arc<dyn TrackLookup>,
        app: Arc<dyn MprisApp>,
    ) -> Self {
        Self {
            player,
            tracks,
            app,
            publisher: Mutex::new(None),
        }
    }
}

impl CoreObserver for MprisSyncSink {
    /// False when the player cannot be exported, so the hub stops sending it events.
    fn start(&self) -> bool {
        let initial = self.player.state().ok();
        let Some(server) =
            MprisBridge::start(self.player.clone(), self.tracks.clone(), self.app.clone())
        else {
            return false;
        };
        let publisher = MprisPublisher::new(Box::new(server), self.tracks.clone(), initial);
        *self
            .publisher
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(publisher);
        true
    }

    fn observe(&self, event: CoreEvent) {
        let mut publisher = self
            .publisher
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(publisher) = publisher.as_mut() {
            publisher.handle(event);
        }
    }
}
