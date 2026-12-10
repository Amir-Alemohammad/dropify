use std::io::{self, Read, Seek, SeekFrom};

use crate::constants::id3v2::{
    ID3V2_FLAGS_INDEX, ID3V2_FOOTER_FLAG, ID3V2_FOOTER_LEN, ID3V2_HEADER_LEN, ID3V2_MAGIC,
    ID3V2_SIZE_INDEX, SYNCSAFE_BITS, SYNCSAFE_MASK,
};

/// The ID3v2 tags at the start of a file, measured by their declared sizes. symphonia does not
/// read these tags (lofty does), and scanning through one can find a false frame header in it
/// (R104), so the probe is handed the bytes after them.
pub(crate) struct Id3v2Prefix;

impl Id3v2Prefix {
    /// Bytes taken by the ID3v2 tags in a row at the start of `source`; zero when there are
    /// none. Leaves the position unspecified.
    pub(crate) fn length<S: Read + Seek>(source: &mut S) -> io::Result<u64> {
        let mut length = 0;
        while let Some(tag_len) = Self::tag_len_at(source, length)? {
            length += tag_len;
        }
        Ok(length)
    }

    /// Length of the tag starting at `offset`, header and footer included, or `None` when no
    /// valid ID3v2 header is there.
    fn tag_len_at<S: Read + Seek>(source: &mut S, offset: u64) -> io::Result<Option<u64>> {
        source.seek(SeekFrom::Start(offset))?;
        let mut header = [0u8; ID3V2_HEADER_LEN as usize];
        if Self::read_full(source, &mut header)? < header.len() || !header.starts_with(ID3V2_MAGIC)
        {
            return Ok(None);
        }
        let Some(size) = Self::syncsafe(&header[ID3V2_SIZE_INDEX..]) else {
            return Ok(None);
        };
        let footer = if header[ID3V2_FLAGS_INDEX] & ID3V2_FOOTER_FLAG != 0 {
            ID3V2_FOOTER_LEN
        } else {
            0
        };
        Ok(Some(ID3V2_HEADER_LEN + size + footer))
    }

    /// The value of syncsafe size bytes, or `None` when one has its top bit set (not a tag).
    fn syncsafe(bytes: &[u8]) -> Option<u64> {
        bytes.iter().try_fold(0u64, |value, &byte| {
            (byte & !SYNCSAFE_MASK == 0).then_some((value << SYNCSAFE_BITS) | u64::from(byte))
        })
    }

    /// Reads until `buf` is full or the source ends; returns the bytes read.
    fn read_full<S: Read>(source: &mut S, buf: &mut [u8]) -> io::Result<usize> {
        let mut filled = 0;
        while filled < buf.len() {
            match source.read(&mut buf[filled..])? {
                0 => break,
                read => filled += read,
            }
        }
        Ok(filled)
    }
}
