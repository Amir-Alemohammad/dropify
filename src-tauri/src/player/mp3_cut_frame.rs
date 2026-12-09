use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::constants::limits::MP3_TAIL_SCAN_BYTES;

/// Finds an MP3 whose last frame runs past the end of the file, as an interrupted download
/// leaves it. symphonia treats such a frame as a clean end of stream, so the file would
/// otherwise play as complete.
pub(super) struct Mp3CutFrame;

impl Mp3CutFrame {
    /// Sync word, MPEG version, layer and sample rate: the header bits every frame of one
    /// stream shares.
    const STREAM_BITS: u32 = 0xFFFE_0C00;
    const BITRATE_SHIFT: u32 = 12;
    const BITRATE_MASK: u32 = 0xF;
    /// Bitrate indexes no readable frame uses: free format and the reserved value.
    const UNREADABLE_BITRATES: [u32; 2] = [0x0, 0xF];
    const HEADER_LEN: usize = 4;

    /// True when the bytes after `last_frame` (the last whole frame read, header included)
    /// start another frame of the same stream that the file is too short to hold.
    pub(super) fn follows(path: &Path, last_frame: &[u8]) -> bool {
        let Some(tail) = Self::read_tail(path, last_frame.len()) else {
            return false;
        };
        let Some(end) = Self::end_of(&tail, last_frame) else {
            return false;
        };
        Self::starts_frame_of(&tail[end..], last_frame)
    }

    fn read_tail(path: &Path, frame_len: usize) -> Option<Vec<u8>> {
        let mut file = File::open(path).ok()?;
        let wanted = (frame_len + MP3_TAIL_SCAN_BYTES) as u64;
        let start = file.metadata().ok()?.len().saturating_sub(wanted);
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut tail = Vec::new();
        file.read_to_end(&mut tail).ok()?;
        Some(tail)
    }

    /// Index just past the last copy of `frame` in `tail`.
    fn end_of(tail: &[u8], frame: &[u8]) -> Option<usize> {
        if frame.is_empty() {
            return None;
        }
        tail.windows(frame.len())
            .rposition(|window| window == frame)
            .map(|start| start + frame.len())
    }

    fn starts_frame_of(rest: &[u8], last_frame: &[u8]) -> bool {
        let (Some(next), Some(last)) = (Self::header(rest), Self::header(last_frame)) else {
            return false;
        };
        let bitrate = (next >> Self::BITRATE_SHIFT) & Self::BITRATE_MASK;
        next & Self::STREAM_BITS == last & Self::STREAM_BITS
            && !Self::UNREADABLE_BITRATES.contains(&bitrate)
    }

    fn header(bytes: &[u8]) -> Option<u32> {
        let word: [u8; Self::HEADER_LEN] = bytes.get(..Self::HEADER_LEN)?.try_into().ok()?;
        Some(u32::from_be_bytes(word))
    }
}
