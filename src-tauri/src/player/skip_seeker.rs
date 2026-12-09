use std::collections::VecDeque;

use symphonia::core::formats::{SeekMode, SeekTo};
use symphonia::core::packet::Packet;
use symphonia::core::units::Timestamp;

use super::decode_error::DecodeError;
use crate::constants::limits::SEEK_REFERENCE_PACKETS;
use crate::errors::AppError;
use crate::metadata::AudioContainer;

/// Seeks by reading packet headers forward from the start, for an MP3 whose own seek refuses
/// positions past its guessed length. Nothing is decoded and only a few packets are kept.
pub(super) struct SkipSeeker;

impl SkipSeeker {
    /// Rewinds `container` and reads up to the packet that holds `target`. Returns that packet
    /// preceded by a few reference packets, oldest first, ready to be decoded again; `None`
    /// when the stream ends before `target`.
    pub(super) fn seek(
        container: &mut AudioContainer,
        target: Timestamp,
    ) -> Result<Option<VecDeque<Packet>>, AppError> {
        let track_id = container.track_id;
        container
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Timestamp {
                    ts: Timestamp::ZERO,
                    track_id,
                },
            )
            .map_err(DecodeError::stream)?;
        let mut kept = VecDeque::with_capacity(SEEK_REFERENCE_PACKETS + 1);
        while let Some(packet) = container.next_packet().map_err(DecodeError::stream)? {
            let reached = Self::covers(&packet, target);
            kept.push_back(packet);
            if reached {
                return Ok(Some(kept));
            }
            if kept.len() > SEEK_REFERENCE_PACKETS {
                kept.pop_front();
            }
        }
        Ok(None)
    }

    fn covers(packet: &Packet, target: Timestamp) -> bool {
        packet.pts.saturating_add(packet.dur) > target
    }
}
