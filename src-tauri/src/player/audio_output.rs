use std::time::Instant;

use crossbeam_channel::Receiver;

use super::output_stream::OutputStream;
use crate::errors::AppError;

/// Where the audio engine sends sound: the sound card ([`super::RodioOutput`]) or nothing
/// ([`super::NullAudioOutput`], for tests). Created on any thread and moved to the
/// `dropify-audio` thread, which alone opens and holds the stream.
pub trait AudioOutput: Send {
    /// Opens a stream on the default device. Called on the `dropify-audio` thread.
    fn open(&mut self) -> Result<Box<dyn OutputStream>, AppError>;

    /// The clock that paces the engine: one message per position interval.
    fn ticker(&self) -> Receiver<Instant>;
}
