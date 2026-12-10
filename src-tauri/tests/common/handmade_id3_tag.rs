use std::path::{Path, PathBuf};

/// A fake MPEG-1 Layer I frame header (32 kbps, 44.1 kHz, no CRC); its frame is 32 bytes long.
const FALSE_SYNC_HEADER: [u8; 4] = [0xFF, 0xFF, 0x10, 0x00];
const FALSE_SYNC_FRAME_LEN: usize = 32;
/// Enough false frames in a row for symphonia's probe to trust them.
const FALSE_SYNC_FRAMES: usize = 16;
const ID3V2_FOOTER_FLAG: u8 = 0x10;

/// Builds an ID3v2 tag by hand, like the ones some Telegram downloads carry: a lyrics frame
/// whose UTF-16 text has no byte-order mark, and a large cover whose bytes hold a run of false
/// MPEG Layer I frame headers.
pub struct HandmadeId3Tag {
    major: u8,
    footer: bool,
    cover_len: usize,
}

impl HandmadeId3Tag {
    /// An ID3v2.3 tag whose cover takes `cover_len` bytes.
    pub fn v2_3(cover_len: usize) -> Self {
        Self {
            major: 3,
            footer: false,
            cover_len,
        }
    }

    /// An ID3v2.4 tag with a footer.
    pub fn v2_4_with_footer(cover_len: usize) -> Self {
        Self {
            major: 4,
            footer: true,
            cover_len,
        }
    }

    /// The whole tag: header, frames and, when set, the footer.
    pub fn bytes(&self) -> Vec<u8> {
        let mut body = self.frame(b"USLT", &Self::lyrics_without_bom());
        body.extend(self.frame(b"APIC", &self.cover()));
        let mut tag = self.header(b"ID3", body.len());
        tag.extend(&body);
        if self.footer {
            tag.extend(self.header(b"3DI", body.len()));
        }
        tag
    }

    /// Writes `tags` in a row, then the audio frames of the MP3 fixture `audio_of` (its own
    /// tag dropped), to `dir/name`.
    pub fn write_mp3(dir: &Path, name: &str, tags: &[Self], audio_of: &Path) -> PathBuf {
        let mut bytes: Vec<u8> = tags.iter().flat_map(Self::bytes).collect();
        bytes.extend(Self::audio_frames(&std::fs::read(audio_of).unwrap()));
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn audio_frames(file: &[u8]) -> &[u8] {
        if !file.starts_with(b"ID3") {
            return file;
        }
        let size = Self::syncsafe_value(&file[6..10]);
        let footer = if file[5] & ID3V2_FOOTER_FLAG != 0 {
            10
        } else {
            0
        };
        &file[10 + size + footer..]
    }

    fn header(&self, magic: &[u8; 3], body_len: usize) -> Vec<u8> {
        let flags = if self.footer { ID3V2_FOOTER_FLAG } else { 0 };
        let mut header = magic.to_vec();
        header.extend([self.major, 0, flags]);
        header.extend(Self::syncsafe(body_len));
        header
    }

    fn frame(&self, id: &[u8; 4], content: &[u8]) -> Vec<u8> {
        let mut frame = id.to_vec();
        if self.major == 4 {
            frame.extend(Self::syncsafe(content.len()));
        } else {
            frame.extend((content.len() as u32).to_be_bytes());
        }
        frame.extend([0, 0]);
        frame.extend(content);
        frame
    }

    /// Encoding 1 (UTF-16) with the byte-order mark left out.
    fn lyrics_without_bom() -> Vec<u8> {
        let mut content = vec![1];
        content.extend(b"eng");
        content.extend([0, 0]);
        content.extend("la la la".encode_utf16().flat_map(u16::to_le_bytes));
        content
    }

    fn cover(&self) -> Vec<u8> {
        let mut content = vec![0];
        content.extend(b"image/jpeg\0");
        content.extend([3, 0]);
        let mut picture = vec![0u8; self.cover_len];
        let start = self.cover_len / 4;
        for frame in 0..FALSE_SYNC_FRAMES {
            let at = start + frame * FALSE_SYNC_FRAME_LEN;
            picture[at..at + FALSE_SYNC_HEADER.len()].copy_from_slice(&FALSE_SYNC_HEADER);
        }
        content.extend(picture);
        content
    }

    fn syncsafe(value: usize) -> [u8; 4] {
        [21, 14, 7, 0].map(|shift| ((value >> shift) & 0x7F) as u8)
    }

    fn syncsafe_value(bytes: &[u8]) -> usize {
        bytes
            .iter()
            .fold(0, |value, byte| (value << 7) | usize::from(byte & 0x7F))
    }
}
