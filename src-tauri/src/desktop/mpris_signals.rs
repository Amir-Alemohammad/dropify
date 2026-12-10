use mpris_server::{Property, Server, Signal, Time};
use tauri::async_runtime;
use tracing::warn;

use super::MprisInterface;

/// Where `MprisPublisher` sends its signals. Abstracts the bus so the publisher can be
/// tested without one.
pub trait MprisSignals: Send {
    fn properties_changed(&self, properties: Vec<Property>);
    fn seeked(&self, position: Time);
}

/// Called on the MPRIS observer thread only: blocking there until the signal is written
/// holds up nothing else.
impl MprisSignals for Server<MprisInterface> {
    fn properties_changed(&self, properties: Vec<Property>) {
        let sent = async_runtime::block_on(Server::properties_changed(self, properties));
        if let Err(error) = sent {
            warn!(%error, "cannot signal the MPRIS property changes");
        }
    }

    fn seeked(&self, position: Time) {
        let sent = async_runtime::block_on(self.emit(Signal::Seeked { position }));
        if let Err(error) = sent {
            warn!(%error, "cannot signal the MPRIS seek");
        }
    }
}
