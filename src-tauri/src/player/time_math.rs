use crate::constants::timing::{NANOS_PER_MILLI, NANOS_PER_SECOND};

/// The one place that converts between milliseconds, nanoseconds and audio frames.
pub(super) struct TimeMath;

impl TimeMath {
    pub(super) fn millis_to_nanos(millis: u64) -> u128 {
        u128::from(millis) * NANOS_PER_MILLI
    }

    pub(super) fn nanos_to_millis(nanos: u128) -> u64 {
        u64::try_from(nanos / NANOS_PER_MILLI).unwrap_or(u64::MAX)
    }

    pub(super) fn frames_in_nanos(nanos: u128, sample_rate: u32) -> u64 {
        let frames = nanos * u128::from(sample_rate) / NANOS_PER_SECOND;
        u64::try_from(frames).unwrap_or(u64::MAX)
    }

    pub(super) fn frames_to_millis(frames: u64, sample_rate: u32) -> u64 {
        let nanos = u128::from(frames) * NANOS_PER_SECOND / u128::from(sample_rate.max(1));
        Self::nanos_to_millis(nanos)
    }
}
