//! Playback engine and queue.

mod decode_error;
mod decode_failure_slot;
mod skip_seeker;
mod stream_position;
mod time_math;
mod track_decoder;
mod track_length;

pub use decode_failure_slot::DecodeFailureSlot;
pub use track_decoder::TrackDecoder;
