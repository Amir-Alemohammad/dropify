//! Log file naming and retention.

/// Rolling files are named `<prefix>.<YYYY-MM-DD>.<suffix>`.
pub const LOG_FILE_PREFIX: &str = "dropify";
pub const LOG_FILE_SUFFIX: &str = "log";
pub const LOG_FILES_KEPT: usize = 7;
