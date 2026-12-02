use serde::{Serialize, Serializer};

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
    #[error("could not decode audio: {0}")]
    Decode(String),
    #[error("could not write tags: {0}")]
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
    /// Stable snake_case identifier the UI switches on.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "io",
            Self::Database(_) => "database",
            Self::NotFound(_) => "not_found",
            Self::InvalidInput(_) => "invalid_input",
            Self::Decode(_) => "decode",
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
