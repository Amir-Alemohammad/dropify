//! Texts the folder watcher reports as its health.

/// The watched folder is gone; the watcher keeps looking for it.
pub const WATCH_ERROR_FOLDER_MISSING: &str =
    "The music folder is missing. Dropify will keep looking for it.";
/// The system's file watch limit is reached; the folder is checked once a minute instead.
pub const WATCH_ERROR_INOTIFY_LIMIT: &str =
    "Too many files are being watched on this system (fs.inotify.max_user_watches). \
Raise it with `sudo sysctl fs.inotify.max_user_watches=524288`. Until then Dropify checks the folder once a minute.";
/// Prefix for any other reason the watch could not start.
pub const WATCH_ERROR_PREFIX: &str = "Could not watch the music folder: ";
/// ENOSPC: inotify reports a full watch table this way too.
pub const NO_SPACE_OS_ERROR: i32 = 28;
/// The watcher thread could not be started.
pub const WATCH_ERROR_THREAD: &str = "Could not start the folder watcher.";
