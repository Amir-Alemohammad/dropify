use crate::constants::limits::{VOLUME_CURVE_RANGE, VOLUME_LEVEL_MAX};

/// Maps a volume level (0-100) to an output amplitude (0.0-1.0) on a logarithmic curve, so
/// equal steps of the slider sound like equal steps of loudness (FR-005-10).
pub struct VolumeCurve;

impl VolumeCurve {
    /// `amp = (10^(level/50) - 1) / 99`: 0 is silent, 100 is full amplitude. A level that is
    /// not a number is silent.
    pub fn amplitude(level: f32) -> f32 {
        if level.is_nan() {
            return 0.0;
        }
        let share = level.clamp(0.0, VOLUME_LEVEL_MAX) / VOLUME_LEVEL_MAX;
        (VOLUME_CURVE_RANGE.powf(share) - 1.0) / (VOLUME_CURVE_RANGE - 1.0)
    }
}
