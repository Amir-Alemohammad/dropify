use symphonia::core::errors::Error;

use crate::errors::AppError;

/// Turns symphonia failures into the playback error codes the UI switches on.
pub(super) struct DecodeError;

impl DecodeError {
    /// A codec symphonia has no decoder for, or a feature it does not support.
    pub(super) fn unsupported(reason: impl std::fmt::Display) -> AppError {
        AppError::UnsupportedCodec(reason.to_string())
    }

    /// A failure while reading or decoding the stream.
    pub(super) fn stream(error: Error) -> AppError {
        match error {
            Error::Unsupported(feature) => Self::unsupported(feature),
            other => AppError::DecodeFailed(other.to_string()),
        }
    }

    pub(super) fn failed(reason: impl Into<String>) -> AppError {
        AppError::DecodeFailed(reason.into())
    }
}
