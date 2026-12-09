use std::time::Instant;

use crossbeam_channel::Receiver;

use super::audio_output::AudioOutput;
use super::output_stream::OutputStream;
use super::rodio_stream::RodioStream;
use crate::constants::timing::POSITION_EVENT_INTERVAL;
use crate::errors::AppError;

/// The sound card, through rodio and cpal. Holds no device until the engine thread opens one,
/// so it can be created anywhere and moved to that thread.
#[derive(Debug, Default)]
pub struct RodioOutput;

impl RodioOutput {
    pub fn new() -> Self {
        Self
    }
}

impl AudioOutput for RodioOutput {
    fn open(&mut self) -> Result<Box<dyn OutputStream>, AppError> {
        Ok(Box::new(RodioStream::open_default()?))
    }

    fn ticker(&self) -> Receiver<Instant> {
        crossbeam_channel::tick(POSITION_EVENT_INTERVAL)
    }
}
