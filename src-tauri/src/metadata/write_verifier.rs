use std::path::Path;

use crate::errors::AppError;

/// Checks a file after its tags were written. A failure makes the writer restore the backup.
pub trait WriteVerifier: Send + Sync {
    /// `Ok` when the file reads back with exactly the written values (`None` means that
    /// field was not written) and its audio still opens.
    fn verify(
        &self,
        path: &Path,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError>;
}
