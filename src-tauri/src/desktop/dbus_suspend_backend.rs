use tracing::info;

use super::{GnomeSessionInhibit, LogindInhibit, SuspendBackend};
use crate::errors::AppError;
use crate::types::InhibitHandle;

/// The real suspend backend (R109): GNOME's session manager first, logind when the session
/// manager is not on the bus.
#[derive(Default)]
pub struct DbusSuspendBackend {
    gnome: GnomeSessionInhibit,
}

impl SuspendBackend for DbusSuspendBackend {
    fn inhibit(&self) -> Result<InhibitHandle, AppError> {
        match self.gnome.inhibit() {
            Ok(cookie) => Ok(InhibitHandle::Cookie(cookie)),
            Err(error) => {
                info!(%error, "no GNOME session manager; asking logind instead");
                LogindInhibit::inhibit().map(InhibitHandle::Fd)
            }
        }
    }

    fn release(&self, handle: InhibitHandle) {
        match handle {
            InhibitHandle::Cookie(cookie) => self.gnome.uninhibit(cookie),
            // Closing the descriptor ends the logind inhibition.
            InhibitHandle::Fd(fd) => drop(fd),
        }
    }
}
