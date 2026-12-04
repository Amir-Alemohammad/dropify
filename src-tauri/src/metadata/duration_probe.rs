use std::fs::File;
use std::path::Path;

use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, Track, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::Duration;

/// Finds a track length with symphonia when the tag library reports none.
/// Reads container timestamps first; walks packet headers (no decoding, no
/// whole-file buffer) only when the container states no length.
#[derive(Debug, Clone, Copy, Default)]
pub struct DurationProbe;

impl DurationProbe {
    /// Duration in milliseconds, or `None` when it cannot be found.
    pub fn probe(path: &Path) -> Option<u64> {
        let mut format = Self::open(path)?;
        let track = format.default_track(TrackType::Audio)?.clone();
        let ticks = Self::declared_ticks(&track)
            .or_else(|| Self::summed_packet_ticks(format.as_mut(), track.id))?;
        let millis = track.time_base?.calc_duration(ticks)?.as_millis();
        u64::try_from(millis).ok().filter(|ms| *ms > 0)
    }

    /// True when the first audio packet of the file can be read: the container still parses
    /// after a tag write.
    pub fn first_packet_readable(path: &Path) -> bool {
        Self::first_packet(path).is_some()
    }

    fn first_packet(path: &Path) -> Option<()> {
        let mut format = Self::open(path)?;
        let track_id = format.default_track(TrackType::Audio)?.id;
        loop {
            let packet = format.next_packet().ok()??;
            if packet.track_id == track_id {
                return Some(());
            }
        }
    }

    fn open(path: &Path) -> Option<Box<dyn FormatReader + 'static>> {
        let file = File::open(path).ok()?;
        let stream = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        symphonia::default::get_probe()
            .probe(
                &hint,
                stream,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .ok()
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
