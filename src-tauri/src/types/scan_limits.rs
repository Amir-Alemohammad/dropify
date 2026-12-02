use crate::constants::limits::{MIN_AUDIO_BYTES, SCAN_MAX_DEPTH};

/// Bounds applied while scanning; tests lower `min_bytes` so small fixtures count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanLimits {
    pub min_bytes: u64,
    pub max_depth: usize,
}

impl Default for ScanLimits {
    fn default() -> Self {
        Self {
            min_bytes: MIN_AUDIO_BYTES,
            max_depth: SCAN_MAX_DEPTH,
        }
    }
}
