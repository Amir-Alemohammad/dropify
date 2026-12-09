use std::num::NonZero;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::packet::Packet;
use symphonia::core::units::{Time, TimeBase};

use super::decode_error::DecodeError;
use super::stream_position::StreamPosition;
use crate::constants::limits::EARLY_END_TOLERANCE_MS;
use crate::constants::timing::{NANOS_PER_MILLI, NANOS_PER_SECOND};
use crate::errors::AppError;
use crate::metadata::{ContainerOpener, DurationProbe};
use crate::types::DecodedInfo;

/// A streaming symphonia decoder for one file, played as a rodio `Source` of interleaved
/// `f32` samples. Holds one decoded packet at a time, never the whole file.
pub struct TrackDecoder {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    time_base: Option<TimeBase>,
    sample_rate: SampleRate,
    channels: ChannelCount,
    declared_ms: Option<u64>,
    buffer: Vec<Sample>,
    cursor: usize,
    frames_to_skip: u64,
    position: StreamPosition,
    failure: Option<AppError>,
}

impl TrackDecoder {
    /// Opens `path` and decodes its first packet, so an unsupported codec or an unreadable
    /// start fails here and not in the middle of playback.
    pub fn open(path: &Path) -> Result<Self, AppError> {
        let format = ContainerOpener::open(path)?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| DecodeError::failed("the file has no audio track"))?;
        let params = Self::audio_params(track.codec_params.as_ref())?;
        let (track_id, time_base) = (track.id, track.time_base);
        let declared_ms = DurationProbe::declared_millis(track);
        let decoder = Self::make_decoder(&params)?;
        let mut source = Self {
            format,
            decoder,
            track_id,
            time_base,
            sample_rate: NonZero::<u32>::MIN,
            channels: NonZero::<u16>::MIN,
            declared_ms,
            buffer: Vec::new(),
            cursor: 0,
            frames_to_skip: 0,
            position: StreamPosition::default(),
            failure: None,
        };
        source.read_first_packet()?;
        Ok(source)
    }

    /// Length, sample rate and channel count of `path`. Falls back to walking packet headers
    /// when the container states no length.
    pub fn probe(path: &Path) -> Result<DecodedInfo, AppError> {
        let source = Self::open(path)?;
        let duration_ms = source
            .declared_ms
            .or_else(|| DurationProbe::probe(path))
            .ok_or_else(|| DecodeError::failed("the file length cannot be determined"))?;
        Ok(DecodedInfo {
            duration_ms,
            sample_rate: source.sample_rate.get(),
            channels: source.channels.get(),
        })
    }

    /// Moves playback to `position_ms` and returns the position of the first sample the source
    /// will yield next. Seeks to the packet before the target, then drops the samples in front
    /// of it.
    pub fn seek(&mut self, position_ms: u64) -> Result<u64, AppError> {
        let target = Self::time_from_millis(position_ms)?;
        let seeked = self
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time: target,
                    track_id: Some(self.track_id),
                },
            )
            .map_err(DecodeError::stream)?;
        self.decoder.reset();
        self.buffer.clear();
        self.cursor = 0;
        self.failure = None;
        self.position.restart_at(position_ms);
        let landed_ns = self.nanos_at(seeked.actual_ts.get())?;
        let target_ns = Self::nanos_from_millis(position_ms);
        let skipped_ns = target_ns.saturating_sub(landed_ns);
        self.frames_to_skip = self.frames_in(skipped_ns);
        Ok(u64::try_from((landed_ns + skipped_ns) / NANOS_PER_MILLI).unwrap_or(u64::MAX))
    }

    /// The error that ended the stream early, if one did. Cleared by `seek`.
    pub fn failure(&self) -> Option<&AppError> {
        self.failure.as_ref()
    }

    /// Takes the error that ended the stream early.
    pub fn take_failure(&mut self) -> Option<AppError> {
        self.failure.take()
    }

    fn audio_params(params: Option<&CodecParameters>) -> Result<AudioCodecParameters, AppError> {
        match params {
            Some(CodecParameters::Audio(audio)) => Ok(audio.clone()),
            _ => Err(DecodeError::unsupported("the track has no audio codec")),
        }
    }

    fn make_decoder(params: &AudioCodecParameters) -> Result<Box<dyn AudioDecoder>, AppError> {
        symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(DecodeError::stream)
    }

    fn read_first_packet(&mut self) -> Result<(), AppError> {
        match self.fill_buffer() {
            Ok(true) => Ok(()),
            Ok(false) => Err(DecodeError::failed("the file has no audio packet")),
            Err(error) => Err(error),
        }
    }

    /// Decodes packets until one yields samples. `Ok(false)` is a clean end of stream.
    fn fill_buffer(&mut self) -> Result<bool, AppError> {
        while let Some(packet) = self.next_audio_packet()? {
            if self.decode_into_buffer(&packet)? {
                self.cursor = self.take_skipped_prefix();
                let yielded = self.buffer.len() - self.cursor;
                if yielded > 0 {
                    self.position
                        .add_frames((yielded / usize::from(self.channels.get())) as u64);
                    return Ok(true);
                }
            }
        }
        self.check_not_cut_short()?;
        Ok(false)
    }

    fn next_audio_packet(&mut self) -> Result<Option<Packet>, AppError> {
        loop {
            match self.format.next_packet().map_err(DecodeError::stream)? {
                Some(packet) if packet.track_id != self.track_id => continue,
                Some(packet) => return Ok(Some(Self::untrimmed_tail(packet))),
                None => return Ok(None),
            }
        }
    }

    /// An MP3 without a Xing header has only an estimated length, and symphonia trims every
    /// packet past that estimate away completely. Such a packet is real audio, so it is kept.
    fn untrimmed_tail(mut packet: Packet) -> Packet {
        if !packet.dur.is_zero() && packet.trim_end >= packet.dur {
            packet.trim_end = Default::default();
        }
        packet
    }

    /// Decodes `packet` into the sample buffer. `Ok(false)` is a damaged packet that is
    /// skipped, as symphonia advises.
    fn decode_into_buffer(&mut self, packet: &Packet) -> Result<bool, AppError> {
        match self.decoder.decode(packet) {
            Ok(decoded) => {
                let spec = decoded.spec();
                self.sample_rate = NonZero::new(spec.rate()).unwrap_or(self.sample_rate);
                self.channels = u16::try_from(spec.channels().count())
                    .ok()
                    .and_then(NonZero::new)
                    .unwrap_or(self.channels);
                self.buffer.clear();
                decoded.copy_to_vec_interleaved(&mut self.buffer);
                Ok(true)
            }
            Err(SymphoniaError::DecodeError(_)) => Ok(false),
            Err(error) => Err(DecodeError::stream(error)),
        }
    }

    /// MP3 and other raw streams report a cut-off file as a clean end, so the stream is
    /// checked against the length its container declared.
    fn check_not_cut_short(&self) -> Result<(), AppError> {
        let Some(declared_ms) = self.declared_ms else {
            return Ok(());
        };
        let played_ms = self.position.millis(self.sample_rate.get());
        match declared_ms.checked_sub(played_ms) {
            Some(missing_ms) if missing_ms > EARLY_END_TOLERANCE_MS => Err(DecodeError::failed(
                format!("the file ends {missing_ms} ms before its declared length"),
            )),
            _ => Ok(()),
        }
    }

    /// Index of the first sample to yield after dropping the frames a seek asked to skip.
    fn take_skipped_prefix(&mut self) -> usize {
        let channels = usize::from(self.channels.get());
        let frames_in_buffer = (self.buffer.len() / channels) as u64;
        let skipped = self.frames_to_skip.min(frames_in_buffer);
        self.frames_to_skip -= skipped;
        skipped as usize * channels
    }

    fn nanos_at(&self, timestamp: i64) -> Result<u128, AppError> {
        let time_base = self
            .time_base
            .ok_or_else(|| DecodeError::failed("the track has no time base"))?;
        time_base
            .calc_time(timestamp.into())
            .and_then(|time| u128::try_from(time.as_nanos()).ok())
            .ok_or_else(|| DecodeError::failed("the seek position is out of range"))
    }

    fn frames_in(&self, nanos: u128) -> u64 {
        let frames = nanos * u128::from(self.sample_rate.get()) / NANOS_PER_SECOND;
        u64::try_from(frames).unwrap_or(u64::MAX)
    }

    fn nanos_from_millis(millis: u64) -> u128 {
        u128::from(millis) * NANOS_PER_MILLI
    }

    fn time_from_millis(millis: u64) -> Result<Time, AppError> {
        Time::try_from_nanos_u128(Self::nanos_from_millis(millis))
            .ok_or_else(|| DecodeError::failed("the seek position is out of range"))
    }
}

impl Iterator for TrackDecoder {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.cursor >= self.buffer.len() && self.failure.is_none() {
            match self.fill_buffer() {
                Ok(true) => {}
                Ok(false) => return None,
                Err(error) => self.failure = Some(error),
            }
        }
        let sample = self.buffer.get(self.cursor).copied()?;
        self.cursor += 1;
        Some(sample)
    }
}

impl Source for TrackDecoder {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.declared_ms.map(Duration::from_millis)
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        let millis = u64::try_from(position.as_millis()).unwrap_or(u64::MAX);
        self.seek(millis)
            .map(drop)
            .map_err(|error| SeekError::Other(Arc::new(error)))
    }
}
