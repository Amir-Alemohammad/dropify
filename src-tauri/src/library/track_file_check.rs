use std::path::Path;

use tracing::warn;

use super::{Fingerprinter, TrackRow};
use crate::constants::tag_writing::TAG_WRITE_STALE_REASON;
use crate::errors::AppError;
use crate::types::FileStamp;

/// Makes sure the file at a track's path is still the file its row describes before anything
/// is written into it. After a folder switch or an outside change, another song can sit at
/// the same path, and writing there would change the wrong file.
pub struct TrackFileCheck;

impl TrackFileCheck {
    /// `Ok` when the size and modification time match the row, or, when they do not, the
    /// content fingerprint does. Otherwise a `TagWrite` error asks for a rescan.
    pub fn ensure_same_file(row: &TrackRow, abs_path: &Path) -> Result<(), AppError> {
        if Self::is_same_file(row, abs_path) {
            return Ok(());
        }
        warn!(track = row.id.0, path = %abs_path.display(), "file differs from the library; not writing");
        Err(AppError::tag_write(TAG_WRITE_STALE_REASON))
    }

    fn is_same_file(row: &TrackRow, abs_path: &Path) -> bool {
        match FileStamp::of(abs_path) {
            None => false,
            Some(stamp) if stamp == row.stamp() => true,
            Some(_) => Fingerprinter::fingerprint(abs_path)
                .is_ok_and(|fingerprint| fingerprint == row.fingerprint),
        }
    }
}
