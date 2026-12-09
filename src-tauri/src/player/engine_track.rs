use std::path::{Path, PathBuf};
use std::time::Duration;

use super::decode_failure_slot::DecodeFailureSlot;
use super::track_length::TrackLength;
use super::TrackDecoder;
use crate::errors::AppError;

/// What the audio engine remembers about a track whose decoder it handed to the output: where
/// it came from, how long it is, where the decoder started and where its failure lands.
pub(super) struct EngineTrack {
    path: PathBuf,
    length: TrackLength,
    failure: DecodeFailureSlot,
    origin_ms: u64,
}

impl EngineTrack {
    /// Opens `path` at its start. Returns the track and the decoder to hand to the output.
    pub(super) fn open(path: PathBuf) -> Result<(Self, TrackDecoder), AppError> {
        let decoder = TrackDecoder::open(&path)?;
        Ok((Self::describe(path, &decoder, 0), decoder))
    }

    /// Opens `path` at `start_ms`. `Ok(None)` when there is no audio there: it is past the
    /// end the file really has, so the track is over rather than failed.
    pub(super) fn open_at(
        path: PathBuf,
        start_ms: u64,
    ) -> Result<Option<(Self, TrackDecoder)>, AppError> {
        let mut decoder = TrackDecoder::open(&path)?;
        let Some(origin_ms) = Self::seek_from_start(&mut decoder, start_ms)? else {
            return Ok(None);
        };
        Ok(Some((Self::describe(path, &decoder, origin_ms), decoder)))
    }

    /// A fresh decoder for this track at `position_ms`, used to seek and to resume on a new
    /// device. Seeking happens here, on the engine thread, never in the output's callback, and
    /// the length found on the first open is reused.
    ///
    /// `Ok(None)` when there is no audio at `position_ms`: it is past the end the file really
    /// has, whatever length it states, so the track is over. A file that no longer opens or
    /// cannot be read there is an error.
    pub(super) fn reopen_at(&mut self, position_ms: u64) -> Result<Option<TrackDecoder>, AppError> {
        let mut decoder = TrackDecoder::reopen(&self.path, self.length)?;
        let Some(origin_ms) = Self::seek_from_start(&mut decoder, position_ms)? else {
            return Ok(None);
        };
        *self = Self::describe(self.path.clone(), &decoder, origin_ms);
        Ok(Some(decoder))
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// True when `position_ms` is at or past the end of a track of known length.
    pub(super) fn is_end(&self, position_ms: u64) -> bool {
        self.length
            .millis()
            .is_some_and(|length| position_ms >= length)
    }

    /// The position in the track, given how far the output is into this decoder.
    pub(super) fn position_ms(&self, played: Duration) -> u64 {
        let played_ms = u64::try_from(played.as_millis()).unwrap_or(u64::MAX);
        self.origin_ms.saturating_add(played_ms)
    }

    /// Time left until the end, when the length is known.
    pub(super) fn remaining(&self, played: Duration) -> Option<Duration> {
        let length_ms = self.length.millis()?;
        let left_ms = length_ms.saturating_sub(self.position_ms(played));
        Some(Duration::from_millis(left_ms))
    }

    /// The error that ended the decoder early, if any.
    pub(super) fn take_failure(&self) -> Option<AppError> {
        self.failure.take()
    }

    /// Moves a freshly opened decoder to `position_ms`; `Ok(None)` when no audio is there.
    fn seek_from_start(
        decoder: &mut TrackDecoder,
        position_ms: u64,
    ) -> Result<Option<u64>, AppError> {
        if position_ms == 0 {
            return Ok(Some(0));
        }
        decoder.seek_or_end(position_ms)
    }

    fn describe(path: PathBuf, decoder: &TrackDecoder, origin_ms: u64) -> Self {
        Self {
            path,
            length: decoder.length(),
            failure: decoder.failure_slot(),
            origin_ms,
        }
    }
}
