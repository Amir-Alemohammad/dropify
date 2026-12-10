use std::sync::Arc;

use mpris_server::Server;
use tauri::async_runtime;
use tracing::{info, warn};

use super::{MprisApp, MprisInterface, MprisPlayer, TrackLookup};
use crate::constants::mpris::MPRIS_BUS_NAME_SUFFIX;

/// Exports the player on the session bus as `org.mpris.MediaPlayer2.dropify` (FR-009-1), so
/// media keys, the GNOME sound menu and the lock screen control it (FR-009-2). No key is
/// grabbed: GNOME sends media keys to the MPRIS player.
///
/// `mpris-server`'s `Server` is `Send`, and its zbus connection (async-io backend) runs its
/// own executor thread, which answers calls and property reads. Starting it blocks only the
/// MPRIS observer thread.
pub struct MprisBridge;

impl MprisBridge {
    /// The exported server, or `None` (logged) without a session bus or with the name
    /// taken: Dropify then runs without MPRIS.
    pub fn start(
        player: Arc<dyn MprisPlayer>,
        tracks: Arc<dyn TrackLookup>,
        app: Arc<dyn MprisApp>,
    ) -> Option<Server<MprisInterface>> {
        let interface = MprisInterface::new(player, tracks, app);
        match async_runtime::block_on(Server::new(MPRIS_BUS_NAME_SUFFIX, interface)) {
            Ok(server) => {
                info!(bus_name = %server.bus_name(), "MPRIS player exported");
                Some(server)
            }
            Err(error) => {
                warn!(%error, "MPRIS is off: cannot export the player on the session bus");
                None
            }
        }
    }
}
