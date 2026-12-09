use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;

use super::audio_output::AudioOutput;
use super::output_stream::OutputStream;
use super::TrackDecoder;
use crate::errors::AppError;

/// The engine's output: opened on first use, dropped when the device fails, opened again on
/// the default device when asked. Keeps the amplitude across reopenings.
pub(super) struct OutputDevice {
    output: Box<dyn AudioOutput>,
    stream: Option<Box<dyn OutputStream>>,
    amplitude: f32,
}

impl OutputDevice {
    pub(super) fn new(output: Box<dyn AudioOutput>) -> Self {
        Self {
            output,
            stream: None,
            amplitude: 1.0,
        }
    }

    pub(super) fn ticker(&self) -> Receiver<Instant> {
        self.output.ticker()
    }

    pub(super) fn is_open(&self) -> bool {
        self.stream.is_some()
    }

    /// Opens a stream on the default device unless one is open.
    pub(super) fn open(&mut self) -> Result<(), AppError> {
        if self.stream.is_none() {
            let mut stream = self.output.open()?;
            stream.set_amplitude(self.amplitude);
            self.stream = Some(stream);
        }
        Ok(())
    }

    /// Drops the stream and everything queued on it.
    pub(super) fn close(&mut self) {
        self.stream = None;
    }

    pub(super) fn has_failed(&self) -> bool {
        self.stream
            .as_ref()
            .is_some_and(|stream| stream.has_failed())
    }

    pub(super) fn append(&mut self, source: TrackDecoder) {
        self.with_stream(|stream| stream.append(source));
    }

    pub(super) fn play(&mut self) {
        self.with_stream(|stream| stream.play());
    }

    pub(super) fn pause(&mut self) {
        self.with_stream(|stream| stream.pause());
    }

    pub(super) fn clear(&mut self) {
        self.with_stream(|stream| stream.clear());
    }

    pub(super) fn set_amplitude(&mut self, amplitude: f32) {
        self.amplitude = amplitude;
        self.with_stream(|stream| stream.set_amplitude(amplitude));
    }

    pub(super) fn on_tick(&mut self) {
        self.with_stream(|stream| stream.on_tick());
    }

    pub(super) fn position(&self) -> Duration {
        self.stream
            .as_ref()
            .map_or(Duration::ZERO, |stream| stream.position())
    }

    pub(super) fn queued(&self) -> usize {
        self.stream.as_ref().map_or(0, |stream| stream.queued())
    }

    fn with_stream(&mut self, action: impl FnOnce(&mut dyn OutputStream)) {
        if let Some(stream) = self.stream.as_deref_mut() {
            action(stream);
        }
    }
}
