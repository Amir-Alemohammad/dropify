//! Folder names and environment variables used to locate application directories.

pub const APP_DIR_NAME: &str = "dropify";

pub const HOME_VAR: &str = "HOME";
pub const XDG_DATA_HOME_VAR: &str = "XDG_DATA_HOME";
pub const XDG_CONFIG_HOME_VAR: &str = "XDG_CONFIG_HOME";
pub const XDG_STATE_HOME_VAR: &str = "XDG_STATE_HOME";
pub const XDG_CACHE_HOME_VAR: &str = "XDG_CACHE_HOME";

pub const DEFAULT_DATA_HOME: &str = ".local/share";
pub const DEFAULT_CONFIG_HOME: &str = ".config";
pub const DEFAULT_STATE_HOME: &str = ".local/state";
pub const DEFAULT_CACHE_HOME: &str = ".cache";

pub const ROOT_DATA_DIR: &str = "data";
pub const ROOT_CONFIG_DIR: &str = "config";
pub const ROOT_STATE_DIR: &str = "state";
pub const ROOT_CACHE_DIR: &str = "cache";

pub const SETTINGS_FILE_NAME: &str = "settings.toml";
pub const SETTINGS_TEMP_EXTENSION: &str = "toml.tmp";
pub const SETTINGS_BAD_EXTENSION: &str = "toml.bad";
/// Default music folder, relative to `$HOME` (only a default; never created or read).
pub const DEFAULT_WATCHED_SUBPATH: &str = "Downloads/Telegram Desktop";

/// Folder under the cache directory that holds cover thumbnails.
pub const COVERS_DIR_NAME: &str = "covers";
pub const COVER_EXTENSION: &str = "jpg";
pub const COVER_TEMP_EXTENSION: &str = "jpg.tmp";
