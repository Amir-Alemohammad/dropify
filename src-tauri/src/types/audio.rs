/// What a probe learns about a playable file without decoding all of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedInfo {
    pub duration_ms: u64,
    pub sample_rate: u32,
    pub channels: u16,
}
