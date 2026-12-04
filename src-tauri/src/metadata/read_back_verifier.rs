use std::path::Path;

use lofty::file::TaggedFileExt;
use lofty::tag::Accessor;

use lofty::file::TaggedFile;
use lofty::probe::Probe;

use super::{FirstPacketDecoder, WriteVerifier};
use crate::constants::tag_writing::TAG_WRITE_READ_BACK_REASON;
use crate::errors::AppError;

/// Re-reads the tags with lofty and the first audio packet with symphonia.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReadBackVerifier;

impl ReadBackVerifier {
    /// Reads by content, not by extension: an Opus stream may sit in an `.ogg` file.
    fn read(path: &Path) -> Result<TaggedFile, AppError> {
        Probe::open(path)
            .map_err(|e| AppError::Decode(e.to_string()))?
            .guess_file_type()?
            .read()
            .map_err(|e| AppError::Decode(e.to_string()))
    }

    fn check_field(
        name: &str,
        expected: Option<&str>,
        found: Option<&str>,
    ) -> Result<(), AppError> {
        match expected {
            Some(value) if found != Some(value) => {
                tracing::warn!(
                    field = name,
                    ?found,
                    expected = value,
                    "tag read back differently"
                );
                Err(AppError::tag_write(format!(
                    "the {name} {TAG_WRITE_READ_BACK_REASON}"
                )))
            }
            _ => Ok(()),
        }
    }
}

impl WriteVerifier for ReadBackVerifier {
    fn verify(
        &self,
        path: &Path,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        let tagged = Self::read(path)?;
        let tag = tagged
            .primary_tag()
            .ok_or_else(|| AppError::Decode("the file has no tag after writing".to_owned()))?;
        Self::check_field("title", title, tag.title().as_deref())?;
        Self::check_field("artist", artist, tag.artist().as_deref())?;
        FirstPacketDecoder::check(path)?;
        Ok(())
    }
}
