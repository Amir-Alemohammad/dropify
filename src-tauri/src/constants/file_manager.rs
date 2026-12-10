//! The freedesktop file manager call behind "Show in folder" (FR-006-6, R80).

/// The command-line client of the session bus.
pub const GDBUS_PROGRAM: &str = "gdbus";
/// Opens a folder with the default file manager.
pub const XDG_OPEN_PROGRAM: &str = "xdg-open";
/// Bus name of the file manager.
pub const FILE_MANAGER_DESTINATION: &str = "org.freedesktop.FileManager1";
/// Object path of the file manager.
pub const FILE_MANAGER_OBJECT_PATH: &str = "/org/freedesktop/FileManager1";
/// Method that opens a folder with the given files selected.
pub const SHOW_ITEMS_METHOD: &str = "org.freedesktop.FileManager1.ShowItems";
/// The startup id argument of `ShowItems`; empty means none.
pub const EMPTY_STARTUP_ID: &str = "";
/// Scheme and empty host of a local file URI.
pub const FILE_URI_PREFIX: &str = "file://";
/// Host some file managers put in a local file URI (`file://localhost/...`).
pub const LOCALHOST_URI_HOST: &str = "localhost";
/// Prefix of a command-line flag; flags are not files to open.
pub const FLAG_PREFIX: &str = "-";
/// Toast text when a launch asks for something that is not a playable audio file.
pub const OPEN_REFUSED_MESSAGE: &str = "Dropify can only open mp3, m4a, flac, ogg and wav files";
