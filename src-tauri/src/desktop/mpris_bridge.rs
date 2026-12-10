use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use mpris_server::Server;
use tauri::async_runtime;
use tracing::{info, warn};

use super::mpris_event::MprisEvent;
use super::{MprisApp, MprisInterface, MprisPlayer, MprisPublisher, TrackLookup};
use crate::constants::mpris::MPRIS_BUS_NAME_SUFFIX;
use crate::constants::threads::MPRIS_THREAD_NAME;

/// Exports the player on the session bus as `org.mpris.MediaPlayer2.dropify` (FR-009-1), so
/// media keys, the GNOME sound menu and the lock screen control it (FR-009-2). No key is
/// grabbed: GNOME sends media keys to the MPRIS player.
///
/// `mpris-server`'s `Server` is `Send` and its zbus connection runs its own executor thread,
/// which answers calls and property reads. The bridge's own thread only starts the server and
/// then sends the signals for each player event it is given, so neither the player nor the
/// audio thread ever waits on D-Bus.
pub struct MprisBridge;

impl MprisBridge {
    /// Starts the bridge thread; events sent on the returned channel are signalled. Without a
    /// session bus, or with the name taken, it logs a warning and Dropify runs without MPRIS.
    pub fn spawn(
        player: Arc<dyn MprisPlayer>,
        tracks: Arc<dyn TrackLookup>,
        app: Arc<dyn MprisApp>,
    ) -> Option<Sender<MprisEvent>> {
        let (sender, receiver) = mpsc::channel::<MprisEvent>();
        let spawned = thread::Builder::new()
            .name(MPRIS_THREAD_NAME.to_owned())
            .spawn(move || Self::run(player, tracks, app, receiver));
        match spawned {
            Ok(_) => Some(sender),
            Err(error) => {
                warn!(%error, "cannot start the MPRIS thread");
                None
            }
        }
    }

    fn run(
        player: Arc<dyn MprisPlayer>,
        tracks: Arc<dyn TrackLookup>,
        app: Arc<dyn MprisApp>,
        receiver: Receiver<MprisEvent>,
    ) {
        let initial = player.state().ok();
        let interface = MprisInterface::new(player, tracks.clone(), app);
        let server = match async_runtime::block_on(Server::new(MPRIS_BUS_NAME_SUFFIX, interface)) {
            Ok(server) => server,
            Err(error) => {
                warn!(%error, "MPRIS is off: cannot export the player on the session bus");
                return;
            }
        };
        info!(bus_name = %server.bus_name(), "MPRIS player exported");
        let mut publisher = MprisPublisher::new(server, tracks, initial);
        for event in receiver {
            async_runtime::block_on(publisher.handle(event));
        }
    }
}
