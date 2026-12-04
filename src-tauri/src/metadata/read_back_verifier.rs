use std::path::Path;

use lofty::file::TaggedFileExt;
use lofty::tag::Accessor;

use super::{DurationProbe, TagReader, WriteVerifier};
use crate::errors::AppError;

/// Re-reads the tags with lofty and the first audio packet with symphonia.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReadBackVerifier;

impl ReadBackVerifier {
    fn check_field(
        name: &str,
        expected: Option<&str>,
        found: Option<&str>,
    ) -> Result<(), AppError> {
        match expected {
            Some(value) if found != Some(value) => Err(AppError::Decode(format!(
                "the {name} reads back as {found:?}, not {value:?}"
            ))),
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
        let tagged = TagReader::open(path, &path.to_string_lossy())?;
        let tag = tagged
            .primary_tag()
            .ok_or_else(|| AppError::Decode("the file has no tag after writing".to_owned()))?;
        Self::check_field("title", title, tag.title().as_deref())?;
        Self::check_field("artist", artist, tag.artist().as_deref())?;
        if !DurationProbe::first_packet_readable(path) {
            return Err(AppError::Decode(
                "the first audio packet cannot be read after writing".to_owned(),
            ));
        }
        Ok(())
    }
}
