use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::constants::formats::OPUS_HEAD_MAGIC;
use crate::constants::limits::OGG_PROBE_BYTES;

/// Looks at the first Ogg page only, never the whole file.
pub struct OggProbe;

impl OggProbe {
    /// True when the first bytes of the file carry an `OpusHead` marker. Unreadable files are
    /// not Opus (the caller decides what to do with them later).
    pub fn is_opus(path: &Path) -> bool {
        let Ok(file) = File::open(path) else {
            return false;
        };
        let mut head = Vec::with_capacity(OGG_PROBE_BYTES);
        if file
            .take(OGG_PROBE_BYTES as u64)
            .read_to_end(&mut head)
            .is_err()
        {
            return false;
        }
        head.windows(OPUS_HEAD_MAGIC.len())
            .any(|window| window == OPUS_HEAD_MAGIC)
    }
}
