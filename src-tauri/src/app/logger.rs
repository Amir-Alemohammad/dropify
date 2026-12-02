use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{Builder, Rotation};
use tracing_subscriber::fmt;

use crate::constants::logging::{LOG_FILES_KEPT, LOG_FILE_PREFIX, LOG_FILE_SUFFIX};
use crate::errors::AppError;
use crate::paths::AppPaths;

/// Keeps the background log writer alive; dropping it flushes pending lines.
#[derive(Debug)]
pub struct LoggerGuard {
    _worker: WorkerGuard,
}

/// Installs the global file logger in the state directory.
#[derive(Debug)]
pub struct Logger;

impl Logger {
    /// Starts logging to `<state_dir>/dropify.<date>.log` (daily rotation, 7 files kept) and
    /// writes the start line. Fails, without panicking, if a logger is already installed.
    pub fn init(paths: &AppPaths) -> Result<LoggerGuard, AppError> {
        let appender = Builder::new()
            .rotation(Rotation::DAILY)
            .filename_prefix(LOG_FILE_PREFIX)
            .filename_suffix(LOG_FILE_SUFFIX)
            .max_log_files(LOG_FILES_KEPT)
            .build(paths.state_dir())
            .map_err(|error| AppError::Internal(format!("cannot open log file: {error}")))?;
        let (writer, worker) = tracing_appender::non_blocking(appender);
        fmt()
            .with_writer(writer)
            .with_ansi(false)
            .try_init()
            .map_err(|error| AppError::Internal(format!("logger already installed: {error}")))?;
        tracing::info!("Dropify {} starting", env!("CARGO_PKG_VERSION"));
        Ok(LoggerGuard { _worker: worker })
    }
}
