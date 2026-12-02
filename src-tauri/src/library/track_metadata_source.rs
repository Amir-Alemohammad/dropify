use std::path::Path;

use crate::errors::AppError;
use crate::types::TrackMetadata;

/// Reads the tag and guessed values of one audio file (production: `TagReader`).
pub trait TrackMetadataSource: Send + Sync {
    fn read(&self, abs_path: &Path, file_name: &str) -> Result<TrackMetadata, AppError>;
}
