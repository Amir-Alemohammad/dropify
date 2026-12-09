use std::time::Duration;

use super::TrackDecoder;

/// An open output that plays queued tracks one after another, without a gap. Lives on the
/// `dropify-audio` thread only.
pub trait OutputStream {
    /// Queues `source` behind what is already queued.
    fn append(&mut self, source: TrackDecoder);

    fn play(&mut self);

    fn pause(&mut self);

    /// Drops every queued source at once.
    fn clear(&mut self);

    /// Output amplitude, 0.0 to 1.0.
    fn set_amplitude(&mut self, amplitude: f32);

    /// How far into the source now playing the output is.
    fn position(&self) -> Duration;

    /// Sources queued, the one playing included.
    fn queued(&self) -> usize;

    /// True once the device reported an error the stream cannot recover from.
    fn has_failed(&self) -> bool;

    /// The engine's clock ticked. A real device plays on its own; a fake one renders the
    /// interval here.
    fn on_tick(&mut self);
}
