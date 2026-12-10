use std::fs::File;
use std::path::Path;

use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

use super::id3v2_prefix::Id3v2Prefix;
use super::offset_source::OffsetSource;
use crate::errors::AppError;

/// Opens an audio file as a symphonia container reader, the shared probe setup for duration
/// probing, first-packet checks and playback. Reads from the file on demand. Leading ID3v2 tags
/// are skipped: symphonia is handed the bytes after them (R104).
pub(crate) struct ContainerOpener;

impl ContainerOpener {
    pub(crate) fn open(path: &Path) -> Result<Box<dyn FormatReader + 'static>, AppError> {
        let mut file = File::open(path)?;
        let audio_start = Id3v2Prefix::length(&mut file)?;
        let source = OffsetSource::new(file, audio_start)?;
        let stream = MediaSourceStream::new(Box::new(source), Default::default());
        symphonia::default::get_probe()
            .probe(
                &Self::hint(path),
                stream,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|e| AppError::Decode(format!("the container cannot be opened: {e}")))
    }

    fn hint(path: &Path) -> Hint {
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        hint
    }
}
