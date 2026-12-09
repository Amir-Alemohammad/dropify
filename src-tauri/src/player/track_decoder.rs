use std::collections::VecDeque;
use std::num::NonZero;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use symphonia::core::codecs::audio::AudioDecoder;
use symphonia::core::errors::{Error as SymphoniaError, SeekErrorKind};
use symphonia::core::formats::{SeekMode, SeekTo};
use symphonia::core::packet::Packet;
use symphonia::core::units::{Time, Timestamp};

use super::decode_error::DecodeError;
use super::decode_failure_slot::DecodeFailureSlot;
use super::seek_failure::SeekFailure;
use super::skip_seeker::SkipSeeker;
use super::stream_position::StreamPosition;
use super::time_math::TimeMath;
use super::track_length::TrackLength;
use crate::errors::AppError;
use crate::metadata::{AudioContainer, DurationProbe};
use crate::types::DecodedInfo;

/// A streaming symphonia decoder for one file, played as a rodio `Source` of interleaved
/// `f32` samples. Holds one decoded packet at a time, never the whole file.
///
/// The source moves into rodio, so a failure that ends the stream early is recorded in the
/// [`DecodeFailureSlot`] from [`TrackDecoder::failure_slot`], which the caller keeps. A seek
/// whose resulting position matters must call [`TrackDecoder::seek`] before the source is handed
/// over; `Source::try_seek` has no way to report it.
pub struct TrackDecoder {
    container: AudioContainer,
    decoder: Box<dyn AudioDecoder>,
    length: TrackLength,
    sample_rate: SampleRate,
    channels: ChannelCount,
    buffer: Vec<Sample>,
    cursor: usize,
    /// Reference packets read ahead by a skip-seek, decoded before any new ones.
    pending: VecDeque<Packet>,
    frames_to_skip: u64,
    position: StreamPosition,
    finished: bool,
    failure: DecodeFailureSlot,
}

impl TrackDecoder {
    /// Opens `path` and decodes its first packet, so an unsupported codec or an unreadable
    /// start fails here and not in the middle of playback.
    pub fn open(path: &Path) -> Result<Self, AppError> {
        let container = AudioContainer::open(path).map_err(DecodeError::open)?;
        let length = TrackLength::resolve(path, &container);
        Self::start(container, length)
    }

    /// Opens `path` again with the length an earlier open found, so an MP3 without a length
    /// header is not walked a second time.
    pub(super) fn reopen(path: &Path, length: TrackLength) -> Result<Self, AppError> {
        Self::start(
            AudioContainer::open(path).map_err(DecodeError::open)?,
            length,
        )
    }

    /// The length found when the file was first opened.
    pub(super) fn length(&self) -> TrackLength {
        self.length
    }

    fn start(container: AudioContainer, length: TrackLength) -> Result<Self, AppError> {
        let decoder = container.make_decoder().map_err(DecodeError::stream)?;
        let mut source = Self {
            length,
            container,
            decoder,
            sample_rate: NonZero::<u32>::MIN,
            channels: NonZero::<u16>::MIN,
            buffer: Vec::new(),
            cursor: 0,
            pending: VecDeque::new(),
            frames_to_skip: 0,
            position: StreamPosition::default(),
            finished: false,
            failure: DecodeFailureSlot::default(),
        };
        source.read_first_packet()?;
        Ok(source)
    }

    /// Length, sample rate and channel count of `path`. Falls back to walking packet headers
    /// when the container states no length.
    pub fn probe(path: &Path) -> Result<DecodedInfo, AppError> {
        let source = Self::open(path)?;
        let duration_ms = source
            .length
            .millis()
            .or_else(|| DurationProbe::probe(path))
            .ok_or_else(|| DecodeError::failed("the file length cannot be determined"))?;
        Ok(DecodedInfo {
            duration_ms,
            sample_rate: source.sample_rate.get(),
            channels: source.channels.get(),
        })
    }

    /// The slot that receives the error ending this stream early. Clone it before the source
    /// is handed to rodio.
    pub fn failure_slot(&self) -> DecodeFailureSlot {
        self.failure.clone()
    }

    /// Moves playback to `position_ms` and returns the position of the first sample the source
    /// will yield next. Seeks to the packet before the target, then drops the samples in front
    /// of it.
    pub fn seek(&mut self, position_ms: u64) -> Result<u64, AppError> {
        self.seek_to(position_ms).map_err(SeekFailure::into_error)
    }

    /// Like [`Self::seek`], but `Ok(None)` when there is no audio at `position_ms`: it is past
    /// the end the file really has, whatever length it states. Reading failures stay errors.
    pub(super) fn seek_or_end(&mut self, position_ms: u64) -> Result<Option<u64>, AppError> {
        match self.seek_to(position_ms) {
            Ok(landed_ms) => Ok(Some(landed_ms)),
            Err(SeekFailure::PastEnd) => Ok(None),
            Err(SeekFailure::Failed(error)) => Err(error),
        }
    }

    fn seek_to(&mut self, position_ms: u64) -> Result<u64, SeekFailure> {
        let target_ns = TimeMath::millis_to_nanos(position_ms);
        let landed_ts = self.reposition(position_ms)?;
        self.decoder.reset();
        self.buffer.clear();
        self.cursor = 0;
        self.finished = false;
        self.failure.clear();
        let landed_ns = self.nanos_at(landed_ts)?;
        let skipped_ns = target_ns.saturating_sub(landed_ns);
        self.frames_to_skip = TimeMath::frames_in_nanos(skipped_ns, self.sample_rate.get());
        self.position
            .restart_at(TimeMath::nanos_to_millis(landed_ns));
        self.read_after_seek()?;
        Ok(TimeMath::nanos_to_millis(landed_ns + skipped_ns))
    }

    /// Positions the reader at or before `position_ms` and returns where it landed.
    fn reposition(&mut self, position_ms: u64) -> Result<Timestamp, SeekFailure> {
        let time = Self::time_from_millis(position_ms).ok_or(SeekFailure::PastEnd)?;
        let seek = self.container.format.seek(
            SeekMode::Accurate,
            SeekTo::Time {
                time,
                track_id: Some(self.container.track_id),
            },
        );
        match seek {
            Ok(seeked) => {
                self.pending.clear();
                Ok(seeked.actual_ts)
            }
            Err(SymphoniaError::SeekError(SeekErrorKind::OutOfRange))
                if self.is_inside_walked_length(position_ms) =>
            {
                self.seek_by_skipping(time)
            }
            Err(error) => Err(SeekFailure::from_reader(error)),
        }
    }

    /// An MP3 with a guessed length refuses seeks past the guess, though the file runs longer.
    fn is_inside_walked_length(&self, position_ms: u64) -> bool {
        self.container.has_estimated_length()
            && self.length.millis().is_some_and(|ms| position_ms < ms)
    }

    fn seek_by_skipping(&mut self, time: Time) -> Result<Timestamp, SeekFailure> {
        let target = self
            .container
            .time_base
            .and_then(|time_base| time_base.calc_timestamp(time))
            .ok_or(SeekFailure::PastEnd)?;
        self.pending =
            SkipSeeker::seek(&mut self.container, target)?.ok_or(SeekFailure::PastEnd)?;
        Ok(self.pending.front().map_or(target, |packet| packet.pts))
    }

    /// Decodes the first packet of a file; one without audio cannot be played.
    fn read_first_packet(&mut self) -> Result<(), AppError> {
        if self.fill_buffer()? {
            Ok(())
        } else {
            Err(DecodeError::failed("the file has no audio packet"))
        }
    }

    /// Reads ahead after a seek. No audio past the target means the target is past the end.
    fn read_after_seek(&mut self) -> Result<(), SeekFailure> {
        if self.decode_next(SeekFailure::from_reader)? {
            Ok(())
        } else {
            Err(SeekFailure::PastEnd)
        }
    }

    /// Decodes packets until one yields samples. `Ok(false)` is a clean end of stream, checked
    /// for a file cut short.
    fn fill_buffer(&mut self) -> Result<bool, AppError> {
        if self.decode_next(DecodeError::stream)? {
            return Ok(true);
        }
        self.check_not_cut_short()?;
        Ok(false)
    }

    /// Decodes packets until one yields samples. `Ok(false)` when the stream has no more.
    /// `read_error` turns a failure to read the file into the caller's error.
    fn decode_next<E: From<AppError>>(
        &mut self,
        read_error: fn(SymphoniaError) -> E,
    ) -> Result<bool, E> {
        while let Some(packet) = self.next_audio_packet().map_err(read_error)? {
            if self.decode_into_buffer(&packet)? {
                self.position
                    .add_frames((self.buffer.len() / usize::from(self.channels.get())) as u64);
                self.cursor = self.take_skipped_prefix();
                if self.cursor < self.buffer.len() {
                    return Ok(true);
                }
            } else {
                self.account_lost_packet(&packet);
            }
        }
        Ok(false)
    }

    fn next_audio_packet(&mut self) -> Result<Option<Packet>, SymphoniaError> {
        let packet = match self.pending.pop_front() {
            Some(packet) => Some(packet),
            None => self.container.next_packet()?,
        };
        Ok(packet.map(|packet| self.without_estimated_trim(packet)))
    }

    /// symphonia trims the end of an MP3 against its guessed length, which cuts audio out of
    /// the middle of the track. With a guessed length the trim is wrong, so nothing is trimmed.
    fn without_estimated_trim(&self, mut packet: Packet) -> Packet {
        if self.container.has_estimated_length() {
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

    /// A skipped damaged packet still advances the stream by its length.
    fn account_lost_packet(&mut self, packet: &Packet) {
        let lost = packet.dur.get();
        let skipped = self.frames_to_skip.min(lost);
        self.frames_to_skip -= skipped;
        self.position.add_frames(lost);
    }

    /// MP3 and other raw streams report a cut-off file as a clean end, so a stream is checked
    /// against the length its container states, when that length is exact, and against a last
    /// frame the header walk found cut short.
    fn check_not_cut_short(&self) -> Result<(), AppError> {
        if self.length.is_cut() {
            return Err(DecodeError::failed(
                "the file ends in the middle of a frame",
            ));
        }
        let played_ms = self.position.millis(self.sample_rate.get());
        match self.length.shortfall_ms(played_ms) {
            Some(missing_ms) => Err(DecodeError::failed(format!(
                "the file ends {missing_ms} ms before its declared length"
            ))),
            None => Ok(()),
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

    fn nanos_at(&self, timestamp: Timestamp) -> Result<u128, AppError> {
        let time_base = self
            .container
            .time_base
            .ok_or_else(|| DecodeError::failed("the track has no time base"))?;
        let time = time_base
            .calc_time(timestamp)
            .ok_or_else(|| DecodeError::failed("the seek position is out of range"))?;
        Ok(u128::try_from(time.as_nanos()).unwrap_or(0))
    }

    fn time_from_millis(millis: u64) -> Option<Time> {
        Time::try_from_nanos_u128(TimeMath::millis_to_nanos(millis))
    }
}

impl Iterator for TrackDecoder {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.cursor >= self.buffer.len() && !self.finished {
            match self.fill_buffer() {
                Ok(true) => {}
                Ok(false) => self.finished = true,
                Err(error) => {
                    self.finished = true;
                    self.failure.record(error);
                }
            }
        }
        let sample = self.buffer.get(self.cursor).copied()?;
        self.cursor += 1;
        Some(sample)
    }
}

impl Source for TrackDecoder {
    /// The current packet's samples: the rate and channel count may change at its end.
    fn current_span_len(&self) -> Option<usize> {
        Some(self.buffer.len())
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.length.millis().map(Duration::from_millis)
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        let millis = u64::try_from(position.as_millis()).unwrap_or(u64::MAX);
        self.seek(millis)
            .map(drop)
            .map_err(|error| SeekError::Other(Arc::new(error)))
    }
}
