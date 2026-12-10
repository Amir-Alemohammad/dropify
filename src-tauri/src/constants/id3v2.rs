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
/// Position of the major version byte; ID3v2.2 to ID3v2.4 exist.
pub const ID3V2_VERSION_INDEX: usize = 3;
pub const ID3V2_MAJOR_VERSIONS: std::ops::RangeInclusive<u8> = 2..=4;
/// Position of the revision byte, and the value it never takes.
pub const ID3V2_REVISION_INDEX: usize = 4;
pub const ID3V2_INVALID_REVISION: u8 = 0xFF;
