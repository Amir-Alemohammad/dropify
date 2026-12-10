use std::path::Path;

use crate::library::OggProbe;
use crate::player::TrackDecoder;
use crate::types::AudioFormat;

/// Tells whether a file can be played, so a half-written download is not listed.
pub trait DecodeProbe: Send + Sync {
    fn is_playable(&self, path: &Path) -> bool;
}

/// Real probe: the player's decoder opens it, and Opus-in-Ogg is rejected (FR-002-3).
pub struct PlayableProbe;

impl DecodeProbe for PlayableProbe {
    fn is_playable(&self, path: &Path) -> bool {
        let format = path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(|e| AudioFormat::from_extension(&e.to_lowercase()));
        if format == Some(AudioFormat::OggVorbis) && OggProbe::is_opus(path) {
            return false;
        }
        TrackDecoder::probe(path).is_ok()
    }
}
