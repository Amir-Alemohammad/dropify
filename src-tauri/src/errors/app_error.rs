use serde::{Serialize, Serializer};

use crate::constants::tag_writing::{
    TAG_WRITE_FAILED_PREFIX, TAG_WRITE_FAILED_SUFFIX, TAG_WRITE_READ_ONLY_REASON,
};
use crate::types::AppErrorPayload;

/// Every failure a command can return to the UI. Serialises as `{ code, message }`.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("file system error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Database(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("invalid playlist name: {0}")]
    InvalidName(String),
    #[error("could not decode audio: {0}")]
    Decode(String),
    #[error("unsupported audio codec: {0}")]
    UnsupportedCodec(String),
    #[error("playback decode failed: {0}")]
    DecodeFailed(String),
    /// Holds only the reason; the message adds the "Couldn't save into the file" frame once.
    #[error("{}{}{}", TAG_WRITE_FAILED_PREFIX, .0, TAG_WRITE_FAILED_SUFFIX)]
    TagWrite(String),
    #[error("music folder problem: {0}")]
    Folder(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.to_string())
    }
}

impl AppError {
    /// A tag write that failed for `reason`. A `TagWrite` error passes through unchanged, so
    /// the message is never framed twice.
    pub fn tag_write_failed(reason: impl Into<AppError>) -> Self {
        match reason.into() {
            tag_write @ Self::TagWrite(_) => tag_write,
            other => Self::TagWrite(other.to_string()),
        }
    }

    /// A tag write that failed for a plain-text `reason`.
    pub fn tag_write(reason: impl Into<String>) -> Self {
        Self::TagWrite(reason.into())
    }

    /// A tag write refused because the file cannot be written to.
    pub fn tag_write_read_only() -> Self {
        Self::tag_write(TAG_WRITE_READ_ONLY_REASON)
    }

    /// The failure without the tag-write frame, for embedding in a longer reason.
    pub fn reason(&self) -> String {
        match self {
            Self::TagWrite(reason) => reason.clone(),
            other => other.to_string(),
        }
    }

    /// Stable snake_case identifier the UI switches on.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "io",
            Self::Database(_) => "database",
            Self::NotFound(_) => "not_found",
            Self::InvalidInput(_) => "invalid_input",
            Self::InvalidName(_) => "invalid_name",
            Self::Decode(_) => "decode",
            Self::UnsupportedCodec(_) => "unsupported_codec",
            Self::DecodeFailed(_) => "decode_failed",
            Self::TagWrite(_) => "tag_write",
            Self::Folder(_) => "folder",
            Self::Internal(_) => "internal",
        }
    }
}

impl From<&AppError> for AppErrorPayload {
    fn from(error: &AppError) -> Self {
        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        AppErrorPayload::from(self).serialize(serializer)
    }
}
