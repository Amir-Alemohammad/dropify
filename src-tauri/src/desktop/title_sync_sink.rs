use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use serde_json::Value;
use tracing::warn;

use super::{TitleTarget, TitleUpdater, TrackLookup};
use crate::constants::events::PLAYER_STATE;
use crate::constants::threads::WINDOW_TITLE_THREAD_NAME;
use crate::events::EventSink;
use crate::types::PlayerState;

/// An event sink that also keeps the window title in step with `player:state`. The core
/// drives the title, so it follows the track with no WebView (spec 009).
///
/// The event goes on first. The title is set on its own thread, so the player's listener
/// never waits for the window system or the library lookup, and the player's state lock is
/// never held while Tauri is called.
pub struct TitleSyncSink {
    inner: Arc<dyn EventSink>,
    target: Arc<dyn TitleTarget>,
    /// Set by [`Self::bind`]: the library does not exist yet when the sink is created.
    states: OnceLock<Mutex<Sender<PlayerState>>>,
}

impl TitleSyncSink {
    pub fn new(inner: Arc<dyn EventSink>, target: Arc<dyn TitleTarget>) -> Self {
        Self {
            inner,
            target,
            states: OnceLock::new(),
        }
    }

    /// Starts following the player once tracks can be looked up. Binding twice keeps the first.
    pub fn bind(&self, tracks: Arc<dyn TrackLookup>) {
        let updater = TitleUpdater::new(tracks, self.target.clone());
        let (sender, receiver) = mpsc::channel::<PlayerState>();
        let spawned = thread::Builder::new()
            .name(WINDOW_TITLE_THREAD_NAME.to_owned())
            .spawn(move || {
                for state in receiver {
                    updater.apply(&state);
                }
            });
        match spawned {
            Ok(_) => {
                let _ = self.states.set(Mutex::new(sender));
            }
            Err(error) => warn!(%error, "cannot start the window title thread"),
        }
    }

    fn follow(&self, payload: &Value) {
        let Some(states) = self.states.get() else {
            return;
        };
        match serde_json::from_value::<PlayerState>(payload.clone()) {
            Ok(state) => {
                let sender = states.lock().unwrap_or_else(|p| p.into_inner());
                let _ = sender.send(state);
            }
            Err(error) => warn!(%error, "cannot read the player state for the window title"),
        }
    }
}

impl EventSink for TitleSyncSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        if name == PLAYER_STATE {
            self.follow(&payload);
        }
        self.inner.send(name, payload)
    }
}
