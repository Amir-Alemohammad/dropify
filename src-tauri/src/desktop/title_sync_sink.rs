use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use serde_json::Value;
use tracing::warn;

use super::title_event::TitleEvent;
use super::{TitleTarget, TitleUpdater, TrackLookup};
use crate::constants::events::{LIBRARY_CHANGED, PLAYER_STATE};
use crate::constants::threads::WINDOW_TITLE_THREAD_NAME;
use crate::events::EventSink;
use crate::types::{LibraryChanged, PlayerState};

/// An event sink that also keeps the window title in step with `player:state` and with
/// `library:changed` (a tag edit of the playing track). The core
/// drives the title, so it follows the track with no WebView (spec 009).
///
/// The event goes on first. The title is set on its own thread, so the player's listener
/// never waits for the window system or the library lookup, and the player's state lock is
/// never held while Tauri is called.
pub struct TitleSyncSink {
    inner: Arc<dyn EventSink>,
    target: Arc<dyn TitleTarget>,
    /// Set by [`Self::bind`]: the library does not exist yet when the sink is created.
    events: OnceLock<Mutex<Sender<TitleEvent>>>,
}

impl TitleSyncSink {
    pub fn new(inner: Arc<dyn EventSink>, target: Arc<dyn TitleTarget>) -> Self {
        Self {
            inner,
            target,
            events: OnceLock::new(),
        }
    }

    /// Starts following the player once tracks can be looked up. Binding twice keeps the first.
    pub fn bind(&self, tracks: Arc<dyn TrackLookup>) {
        let updater = TitleUpdater::new(tracks, self.target.clone());
        let (sender, receiver) = mpsc::channel::<TitleEvent>();
        let spawned = thread::Builder::new()
            .name(WINDOW_TITLE_THREAD_NAME.to_owned())
            .spawn(move || {
                for event in receiver {
                    match event {
                        TitleEvent::Player(state) => updater.apply(&state),
                        TitleEvent::Library(change) => updater.library_changed(&change),
                        TitleEvent::Refresh => updater.refresh(),
                    }
                }
            });
        match spawned {
            Ok(_) => {
                let _ = self.events.set(Mutex::new(sender));
            }
            Err(error) => warn!(%error, "cannot start the window title thread"),
        }
    }

    /// Shows the last title again, for a main window created after it was set (the
    /// recreated window starts with the configured title).
    pub fn refresh(&self) {
        self.queue(TitleEvent::Refresh);
    }

    fn follow_player(&self, payload: &Value) {
        match serde_json::from_value::<PlayerState>(payload.clone()) {
            Ok(state) => self.queue(TitleEvent::Player(state)),
            Err(error) => warn!(%error, "cannot read the player state for the window title"),
        }
    }

    fn follow_library(&self, payload: &Value) {
        match serde_json::from_value::<LibraryChanged>(payload.clone()) {
            Ok(change) => self.queue(TitleEvent::Library(change)),
            Err(error) => warn!(%error, "cannot read the library change for the window title"),
        }
    }

    fn queue(&self, event: TitleEvent) {
        if let Some(events) = self.events.get() {
            let sender = events.lock().unwrap_or_else(|p| p.into_inner());
            let _ = sender.send(event);
        }
    }
}

impl EventSink for TitleSyncSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        if self.events.get().is_some() {
            match name {
                PLAYER_STATE => self.follow_player(&payload),
                LIBRARY_CHANGED => self.follow_library(&payload),
                _ => {}
            }
        }
        self.inner.send(name, payload)
    }
}
