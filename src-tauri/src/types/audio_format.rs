use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::constants::formats::SUPPORTED_EXTENSIONS;

/// Audio formats the library supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum AudioFormat {
    Mp3,
    M4a,
    Flac,
    OggVorbis,
    Wav,
}

impl AudioFormat {
    /// Maps a file extension (any case, without the dot) to a format.
    pub fn from_extension(extension: &str) -> Option<Self> {
        let lower = extension.to_ascii_lowercase();
        let [mp3, m4a, flac, ogg, wav] = SUPPORTED_EXTENSIONS;
        match lower.as_str() {
            e if e == mp3 => Some(Self::Mp3),
            e if e == m4a => Some(Self::M4a),
            e if e == flac => Some(Self::Flac),
            e if e == ogg => Some(Self::OggVorbis),
            e if e == wav => Some(Self::Wav),
            _ => None,
        }
    }
}
