//! Messages of the settings commands.

/// `update_settings` refuses a different watched folder: only `choose_folder` switches it,
/// because only it scans the new folder behind the scan gate with path reuse off (R33).
pub const WATCHED_FOLDER_CHANGE_MESSAGE: &str =
    "the watched folder can only be changed with choose_folder";
