use std::path::Path;

use super::mp3_cut_frame::Mp3CutFrame;
use super::time_math::TimeMath;
use crate::constants::limits::EARLY_END_TOLERANCE_MS;
use crate::metadata::AudioContainer;

/// The playable length of a track and how far it can be trusted.
#[derive(Debug, Clone, Copy)]
pub(super) struct TrackLength {
    millis: Option<u64>,
    exact: bool,
    /// The walk found the last frame cut off by the end of the file.
    cut: bool,
}

impl TrackLength {
    const UNKNOWN: Self = Self {
        millis: None,
        exact: false,
        cut: false,
    };

    /// The length the container states. For an MP3 whose length is only a bitrate guess, the
    /// frame headers are walked once instead (no decoding), which gives the true length.
    pub(super) fn resolve(path: &Path, container: &AudioContainer) -> Self {
        if container.has_estimated_length() {
            return Self::walked(path).unwrap_or(Self::UNKNOWN);
        }
        Self {
            millis: container.declared_ms,
            exact: true,
            cut: false,
        }
    }

    pub(super) fn millis(&self) -> Option<u64> {
        self.millis
    }

    /// How many milliseconds short of its length the stream ended, when that is more than the
    /// tolerance. Only a length the container states is trusted for this.
    pub(super) fn shortfall_ms(&self, played_ms: u64) -> Option<u64> {
        let declared = self.millis.filter(|_| self.exact)?;
        let missing = declared.checked_sub(played_ms)?;
        (missing > EARLY_END_TOLERANCE_MS).then_some(missing)
    }

    /// True when the file ends in the middle of a frame (an interrupted download).
    pub(super) fn is_cut(&self) -> bool {
        self.cut
    }

    /// Walks the frame headers once: the length of the whole frames, and whether a frame
    /// cut short by the end of the file follows them.
    fn walked(path: &Path) -> Option<Self> {
        let mut container = AudioContainer::open(path).ok()?;
        let rate = container.params.sample_rate?;
        let mut frames = 0u64;
        let mut last_frame = None;
        while let Ok(Some(packet)) = container.next_packet() {
            frames = frames.saturating_add(packet.dur.get());
            last_frame = Some(packet.data);
        }
        Some(Self {
            millis: Some(TimeMath::frames_to_millis(frames, rate)).filter(|ms| *ms > 0),
            exact: false,
            cut: last_frame.is_some_and(|frame| Mp3CutFrame::follows(path, &frame)),
        })
    }
}
