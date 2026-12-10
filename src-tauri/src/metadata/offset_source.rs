use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use symphonia::core::io::MediaSource;

/// A file read as if it began `start` bytes in: positions and the length count from there.
/// Lets symphonia probe the audio behind leading ID3v2 tags. The length is taken when the
/// source is made, so a file that grows afterwards reports its old length; the player only opens
/// settled files.
pub(crate) struct OffsetSource {
    file: File,
    start: u64,
    len: u64,
}

impl OffsetSource {
    pub(crate) fn new(mut file: File, start: u64) -> io::Result<Self> {
        let len = file.metadata()?.len().saturating_sub(start);
        file.seek(SeekFrom::Start(start))?;
        Ok(Self { file, start, len })
    }
}

impl Read for OffsetSource {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}

impl Seek for OffsetSource {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let target = match to {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::End(offset) => self.len.checked_add_signed(offset),
            SeekFrom::Current(offset) => {
                let pos = self.file.stream_position()?.saturating_sub(self.start);
                pos.checked_add_signed(offset)
            }
        }
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek before the start"))?;
        let landed = self.file.seek(SeekFrom::Start(self.start + target))?;
        Ok(landed - self.start)
    }
}

impl MediaSource for OffsetSource {
    fn is_seekable(&self) -> bool {
        self.file.is_seekable()
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.len)
    }
}
