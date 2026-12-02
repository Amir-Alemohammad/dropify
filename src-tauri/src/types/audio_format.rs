use serde::{Deserialize, Serialize};
use ts_rs::TS;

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
        match lower.as_str() {
            "mp3" => Some(Self::Mp3),
            "m4a" => Some(Self::M4a),
            "flac" => Some(Self::Flac),
            "ogg" => Some(Self::OggVorbis),
            "wav" => Some(Self::Wav),
            _ => None,
        }
    }

    /// Stable lowercase name stored in the database. Equal to the file extension on purpose.
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Flac => "flac",
            Self::OggVorbis => "ogg",
            Self::Wav => "wav",
        }
    }

    /// Reads a name written by [`AudioFormat::as_db_str`].
    pub fn from_db_str(name: &str) -> Option<Self> {
        Self::from_extension(name)
    }
}
