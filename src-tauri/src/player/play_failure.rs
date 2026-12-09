use crate::constants::player_messages::{
    PLAY_FAILED_PREFIX, PLAY_FAILED_SEPARATOR, REASON_DAMAGED, REASON_UNREADABLE,
    REASON_UNSUPPORTED,
};
use crate::errors::AppError;

/// The words the owner sees for a track that cannot be played (FR-005-12).
pub(super) struct PlayFailure;

impl PlayFailure {
    /// A short reason for `error`; one the player has no words for keeps its own text.
    pub(super) fn reason(error: &AppError) -> String {
        match error {
            AppError::DecodeFailed(_) | AppError::Decode(_) => REASON_DAMAGED.to_owned(),
            AppError::UnsupportedCodec(_) => REASON_UNSUPPORTED.to_owned(),
            AppError::Io(_) => REASON_UNREADABLE.to_owned(),
            other => other.to_string(),
        }
    }

    /// "Couldn't play <title>: <reason>".
    pub(super) fn message(title: &str, reason: &str) -> String {
        format!("{PLAY_FAILED_PREFIX}{title}{PLAY_FAILED_SEPARATOR}{reason}")
    }
}
