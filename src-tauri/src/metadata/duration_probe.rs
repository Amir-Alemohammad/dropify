use std::path::Path;

use symphonia::core::formats::{FormatReader, Track, TrackType};
use symphonia::core::units::Duration;

use super::container_opener::ContainerOpener;

/// Finds a track length with symphonia when the tag library reports none.
/// Reads container timestamps first; walks packet headers (no decoding, no
/// whole-file buffer) only when the container states no length.
#[derive(Debug, Clone, Copy, Default)]
pub struct DurationProbe;

impl DurationProbe {
    /// Duration in milliseconds, or `None` when it cannot be found.
    pub fn probe(path: &Path) -> Option<u64> {
        let mut format = ContainerOpener::open(path).ok()?;
        let track = format.default_track(TrackType::Audio)?.clone();
        let ticks = Self::declared_ticks(&track)
            .or_else(|| Self::summed_packet_ticks(format.as_mut(), track.id))?;
        Self::ticks_to_millis(&track, ticks)
    }

    /// The length the container states for `track`, without reading any packet.
    pub(crate) fn declared_millis(track: &Track) -> Option<u64> {
        Self::ticks_to_millis(track, Self::declared_ticks(track)?)
    }

    fn ticks_to_millis(track: &Track, ticks: Duration) -> Option<u64> {
        let millis = track.time_base?.calc_duration(ticks)?.as_millis();
        u64::try_from(millis).ok().filter(|ms| *ms > 0)
    }

    fn declared_ticks(track: &Track) -> Option<Duration> {
        track.duration.filter(|d| !d.is_zero())
    }

    fn summed_packet_ticks(format: &mut dyn FormatReader, track_id: u32) -> Option<Duration> {
        let mut total = Duration::ZERO;
        while let Ok(Some(packet)) = format.next_packet() {
            if packet.track_id == track_id {
                total = total.saturating_add(packet.dur);
            }
        }
        (!total.is_zero()).then_some(total)
    }
}
