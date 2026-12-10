use std::os::fd::OwnedFd;

use zbus::blocking::Connection;
use zbus::zvariant;

use crate::constants::suspend::{
    INHIBIT_REASON, LOGIND_INHIBIT_METHOD, LOGIND_INTERFACE, LOGIND_MODE, LOGIND_PATH,
    LOGIND_SERVICE, LOGIND_WHAT, LOGIND_WHO,
};
use crate::errors::AppError;

/// Inhibits sleep through systemd-logind, for sessions without GNOME's session manager
/// (R109). The inhibition lasts while the returned descriptor is open.
pub struct LogindInhibit;

impl LogindInhibit {
    pub fn inhibit() -> Result<OwnedFd, AppError> {
        let connection = Connection::system().map_err(Self::error)?;
        let reply = connection
            .call_method(
                Some(LOGIND_SERVICE),
                LOGIND_PATH,
                Some(LOGIND_INTERFACE),
                LOGIND_INHIBIT_METHOD,
                &(LOGIND_WHAT, LOGIND_WHO, INHIBIT_REASON, LOGIND_MODE),
            )
            .map_err(Self::error)?;
        let fd = reply
            .body()
            .deserialize::<zvariant::OwnedFd>()
            .map_err(Self::error)?;
        Ok(fd.into())
    }

    fn error(error: zbus::Error) -> AppError {
        AppError::Internal(format!("logind: {error}"))
    }
}
