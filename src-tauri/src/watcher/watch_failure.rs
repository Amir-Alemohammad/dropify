use notify::ErrorKind;

use crate::constants::watch::{
    WATCH_ERROR_FOLDER_MISSING, WATCH_ERROR_INOTIFY_LIMIT, WATCH_ERROR_PREFIX,
};

/// ENOSPC: inotify reports a full watch table this way too.
const NO_SPACE_OS_ERROR: i32 = 28;

/// Why the OS watch could not start or went away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchFailure {
    FolderMissing,
    /// The system's inotify watch limit is reached (FR-004-9).
    InotifyLimit,
    Other(String),
}

impl WatchFailure {
    pub fn message(&self) -> String {
        match self {
            Self::FolderMissing => WATCH_ERROR_FOLDER_MISSING.to_owned(),
            Self::InotifyLimit => WATCH_ERROR_INOTIFY_LIMIT.to_owned(),
            Self::Other(reason) => format!("{WATCH_ERROR_PREFIX}{reason}"),
        }
    }
}

impl From<notify::Error> for WatchFailure {
    fn from(error: notify::Error) -> Self {
        match &error.kind {
            ErrorKind::MaxFilesWatch => Self::InotifyLimit,
            ErrorKind::PathNotFound => Self::FolderMissing,
            ErrorKind::Io(io) if io.raw_os_error() == Some(NO_SPACE_OS_ERROR) => Self::InotifyLimit,
            ErrorKind::Io(io) if io.kind() == std::io::ErrorKind::NotFound => Self::FolderMissing,
            _ => Self::Other(error.to_string()),
        }
    }
}
