use mpris_server::zbus::{self, fdo};

use crate::errors::AppError;

/// Reports a player error to the MPRIS client that made the call.
pub struct MprisError;

impl MprisError {
    /// For method calls and property reads.
    pub fn call(error: AppError) -> fdo::Error {
        fdo::Error::Failed(error.to_string())
    }

    /// For property writes.
    pub fn write(error: AppError) -> zbus::Error {
        zbus::Error::Failure(error.to_string())
    }
}
