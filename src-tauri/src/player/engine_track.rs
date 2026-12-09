use std::path::{Path, PathBuf};
use std::time::Duration;

use tracing::debug;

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
    /// Opens `path` at `start_ms`. Returns the track and the decoder to hand to the output.
    pub(super) fn open(path: PathBuf, start_ms: u64) -> Result<(Self, TrackDecoder), AppError> {
        let decoder = TrackDecoder::open(&path)?;
        Self::starting_at(path, decoder, start_ms)
    }

    /// A fresh decoder for this track at `position_ms`, used to seek and to resume on a new
    /// device. Seeking happens here, on the engine thread, never in the output's callback, and
    /// the length found on the first open is reused.
    ///
    /// `Ok(None)` when the file opens but cannot be positioned there: the position is past
    /// the audio it really holds, whatever length it states, so the track is over. A file
    /// that no longer opens is an error.
    pub(super) fn reopen_at(&mut self, position_ms: u64) -> Result<Option<TrackDecoder>, AppError> {
        let decoder = TrackDecoder::reopen(&self.path, self.length)?;
        match Self::starting_at(self.path.clone(), decoder, position_ms) {
            Ok((track, decoder)) => {
                *self = track;
                Ok(Some(decoder))
            }
            Err(error) => {
                debug!(%error, position_ms, "no audio at the seek position; the track is over");
                Ok(None)
            }
        }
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

    fn starting_at(
        path: PathBuf,
        mut decoder: TrackDecoder,
        start_ms: u64,
    ) -> Result<(Self, TrackDecoder), AppError> {
        let origin_ms = if start_ms == 0 {
            0
        } else {
            decoder.seek(start_ms)?
        };
        let track = Self {
            path,
            length: decoder.length(),
            failure: decoder.failure_slot(),
            origin_ms,
        };
        Ok((track, decoder))
    }
}
