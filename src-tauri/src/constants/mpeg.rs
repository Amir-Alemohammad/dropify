//! MPEG audio frame header fields, for spotting a frame cut short at the end of an MP3.

/// Bytes in an MPEG audio frame header.
pub const MPEG_HEADER_LEN: usize = 4;
/// Sync word, MPEG version, layer and sample rate: the header bits every frame of one stream
/// shares.
pub const MPEG_STREAM_BITS: u32 = 0xFFFE_0C00;
/// Position of the bitrate index in the header word.
pub const MPEG_BITRATE_SHIFT: u32 = 12;
pub const MPEG_BITRATE_MASK: u32 = 0xF;
/// Bitrate indexes no readable frame uses: free format and the reserved value.
pub const MPEG_UNREADABLE_BITRATES: [u32; 2] = [0x0, 0xF];
