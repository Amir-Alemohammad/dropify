use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use crate::constants::tag_writing::{ID3V1_MAGIC, ID3V1_TAG_LEN};

/// A file read as if its last bytes were not there. Lets the tag writer read an MP3's ID3v2
/// tag strictly without lofty's strict ID3v1 rules (an empty year is refused), since the
/// writer never rewrites the ID3v1 tag.
pub struct TrimmedFile {
    file: File,
    len: u64,
    pos: u64,
}

impl TrimmedFile {
    /// The file without a trailing ID3v1 tag, if it has one.
    pub fn without_id3v1(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        let len = if Self::ends_with_id3v1(&mut file, size)? {
            size - ID3V1_TAG_LEN
        } else {
            size
        };
        file.seek(SeekFrom::Start(0))?;
        Ok(Self { file, len, pos: 0 })
    }

    fn ends_with_id3v1(file: &mut File, size: u64) -> io::Result<bool> {
        if size < ID3V1_TAG_LEN {
            return Ok(false);
        }
        file.seek(SeekFrom::Start(size - ID3V1_TAG_LEN))?;
        let mut magic = [0u8; ID3V1_MAGIC.len()];
        file.read_exact(&mut magic)?;
        Ok(&magic == ID3V1_MAGIC)
    }
}

impl Read for TrimmedFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = usize::try_from(self.len.saturating_sub(self.pos)).unwrap_or(usize::MAX);
        let limit = buf.len().min(left);
        let read = self.file.read(&mut buf[..limit])?;
        self.pos += read as u64;
        Ok(read)
    }
}

impl Seek for TrimmedFile {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let target = match to {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::End(offset) => self.len.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.pos.checked_add_signed(offset),
        }
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek before the start"))?;
        self.pos = self.file.seek(SeekFrom::Start(target))?;
        Ok(self.pos)
    }
}
