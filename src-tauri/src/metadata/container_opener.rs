use std::fs::File;
use std::path::Path;

use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

use crate::errors::AppError;

/// Opens an audio file as a symphonia container reader, the shared probe setup for duration
/// probing, first-packet checks and playback. Reads from the file on demand.
pub(crate) struct ContainerOpener;

impl ContainerOpener {
    pub(crate) fn open(path: &Path) -> Result<Box<dyn FormatReader + 'static>, AppError> {
        let file = File::open(path)?;
        let stream = MediaSourceStream::new(Box::new(file), Default::default());
        symphonia::default::get_probe()
            .probe(
                &Self::hint(path),
                stream,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|e| AppError::DecodeFailed(format!("the container cannot be opened: {e}")))
    }

    fn hint(path: &Path) -> Hint {
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        hint
    }
}
