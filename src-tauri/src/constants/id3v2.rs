//! ID3v2 tag header fields, for finding where the audio starts behind leading tags.

/// Bytes in an ID3v2 header, and in its optional footer.
pub const ID3V2_HEADER_LEN: u64 = 10;
pub const ID3V2_FOOTER_LEN: u64 = 10;
/// The first bytes of an ID3v2 header.
pub const ID3V2_MAGIC: &[u8; 3] = b"ID3";
/// Position of the flags byte in the header.
pub const ID3V2_FLAGS_INDEX: usize = 5;
/// Header flag telling that a footer follows the tag (ID3v2.4).
pub const ID3V2_FOOTER_FLAG: u8 = 0x10;
/// Position of the four syncsafe size bytes in the header; the size leaves out the header and
/// the footer.
pub const ID3V2_SIZE_INDEX: usize = 6;
/// Each syncsafe byte holds seven bits; the top bit is always clear.
pub const SYNCSAFE_BITS: u32 = 7;
pub const SYNCSAFE_MASK: u8 = 0x7F;
