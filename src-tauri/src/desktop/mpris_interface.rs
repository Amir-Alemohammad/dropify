use std::sync::Arc;

use mpris_server::zbus::{self, fdo};
use mpris_server::RootInterface;

use super::{MprisActions, MprisApp, MprisError, MprisPlayer, MprisStateView, TrackLookup};
use crate::constants::mpris::{MPRIS_DESKTOP_ENTRY, MPRIS_IDENTITY};
use crate::types::{PlayerState, Track};

/// The object Dropify serves at `/org/mpris/MediaPlayer2`. This file has the
/// `org.mpris.MediaPlayer2` interface; `mpris_player_interface.rs` has the player one.
/// Every read asks the player, so it answers with no WebView alive.
pub struct MprisInterface {
    actions: MprisActions,
    player: Arc<dyn MprisPlayer>,
    tracks: Arc<dyn TrackLookup>,
    app: Arc<dyn MprisApp>,
}

impl MprisInterface {
    pub fn new(
        player: Arc<dyn MprisPlayer>,
        tracks: Arc<dyn TrackLookup>,
        app: Arc<dyn MprisApp>,
    ) -> Self {
        Self {
            actions: MprisActions::new(player.clone()),
            player,
            tracks,
            app,
        }
    }

    pub(super) fn actions(&self) -> &MprisActions {
        &self.actions
    }

    pub(super) fn state(&self) -> fdo::Result<PlayerState> {
        self.player.state().map_err(MprisError::call)
    }

    /// The library track of the state, when there is one and it can be read.
    pub(super) fn track(&self, state: &PlayerState) -> Option<Track> {
        state.current.and_then(|id| self.tracks.find(id))
    }

    pub(super) fn loaded(&self) -> fdo::Result<bool> {
        Ok(MprisStateView::loaded(&self.state()?))
    }
}

impl RootInterface for MprisInterface {
    async fn raise(&self) -> fdo::Result<()> {
        self.app.raise();
        Ok(())
    }

    async fn quit(&self) -> fdo::Result<()> {
        self.app.quit();
        Ok(())
    }

    async fn can_quit(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn set_fullscreen(&self, _fullscreen: bool) -> zbus::Result<()> {
        Ok(())
    }

    async fn can_set_fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn can_raise(&self) -> fdo::Result<bool> {
        Ok(true)
    }

    async fn has_track_list(&self) -> fdo::Result<bool> {
        Ok(false)
    }

    async fn identity(&self) -> fdo::Result<String> {
        Ok(MPRIS_IDENTITY.to_owned())
    }

    async fn desktop_entry(&self) -> fdo::Result<String> {
        Ok(MPRIS_DESKTOP_ENTRY.to_owned())
    }

    async fn supported_uri_schemes(&self) -> fdo::Result<Vec<String>> {
        Ok(Vec::new())
    }

    async fn supported_mime_types(&self) -> fdo::Result<Vec<String>> {
        Ok(Vec::new())
    }
}
