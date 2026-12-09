use std::io::ErrorKind;

use symphonia::core::errors::{Error as SymphoniaError, SeekErrorKind};

use super::decode_error::DecodeError;
use crate::errors::AppError;

/// Why a seek did not land: the position is past the audio the file really holds, or reading
/// the file failed. Only the second is a fault of the file.
#[derive(Debug)]
pub enum SeekFailure {
    PastEnd,
    Failed(AppError),
}

impl SeekFailure {
    /// A reader that refuses the position as out of range, or runs into the end of the file,
    /// has no audio there; any other error is a real failure.
    pub fn from_reader(error: SymphoniaError) -> Self {
        match error {
            SymphoniaError::SeekError(SeekErrorKind::OutOfRange) => Self::PastEnd,
            SymphoniaError::IoError(io) if io.kind() == ErrorKind::UnexpectedEof => Self::PastEnd,
            other => Self::Failed(DecodeError::stream(other)),
        }
    }

    pub fn into_error(self) -> AppError {
        match self {
            Self::PastEnd => DecodeError::failed("the seek position is past the end"),
            Self::Failed(error) => error,
        }
    }
}

impl From<AppError> for SeekFailure {
    fn from(error: AppError) -> Self {
        Self::Failed(error)
    }
}
