use std::sync::{Mutex, MutexGuard, PoisonError};

use tracing::warn;
use zbus::blocking::Connection;

use crate::constants::suspend::{
    GNOME_APP_ID, GNOME_INHIBIT_METHOD, GNOME_INHIBIT_SUSPEND_FLAG, GNOME_SESSION_INTERFACE,
    GNOME_SESSION_PATH, GNOME_SESSION_SERVICE, GNOME_TOPLEVEL_XID, GNOME_UNINHIBIT_METHOD,
    INHIBIT_REASON,
};
use crate::errors::AppError;

/// Inhibits suspend through GNOME's session manager, which gsd-power honours (R109). The
/// session drops an inhibition when its bus connection closes, so the connection is kept
/// for as long as Dropify runs.
#[derive(Default)]
pub struct GnomeSessionInhibit {
    connection: Mutex<Option<Connection>>,
}

impl GnomeSessionInhibit {
    /// The cookie of a new suspend inhibition.
    pub fn inhibit(&self) -> Result<u32, AppError> {
        let connection = self.connection()?;
        let reply = connection
            .call_method(
                Some(GNOME_SESSION_SERVICE),
                GNOME_SESSION_PATH,
                Some(GNOME_SESSION_INTERFACE),
                GNOME_INHIBIT_METHOD,
                &(
                    GNOME_APP_ID,
                    GNOME_TOPLEVEL_XID,
                    INHIBIT_REASON,
                    GNOME_INHIBIT_SUSPEND_FLAG,
                ),
            )
            .map_err(Self::error)?;
        reply.body().deserialize::<u32>().map_err(Self::error)
    }

    pub fn uninhibit(&self, cookie: u32) {
        let released = self.connection().and_then(|connection| {
            connection
                .call_method(
                    Some(GNOME_SESSION_SERVICE),
                    GNOME_SESSION_PATH,
                    Some(GNOME_SESSION_INTERFACE),
                    GNOME_UNINHIBIT_METHOD,
                    &(cookie,),
                )
                .map_err(Self::error)
        });
        if let Err(error) = released {
            warn!(%error, "cannot let the computer suspend again");
        }
    }

    /// The session bus connection, opened on first use.
    fn connection(&self) -> Result<Connection, AppError> {
        let mut slot = self.lock();
        if let Some(connection) = slot.as_ref() {
            return Ok(connection.clone());
        }
        let connection = Connection::session().map_err(Self::error)?;
        *slot = Some(connection.clone());
        Ok(connection)
    }

    fn lock(&self) -> MutexGuard<'_, Option<Connection>> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn error(error: zbus::Error) -> AppError {
        AppError::Internal(format!("GNOME session manager: {error}"))
    }
}
