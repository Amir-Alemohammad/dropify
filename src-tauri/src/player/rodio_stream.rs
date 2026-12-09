use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rodio::{CpalError, CpalErrorKind, DeviceSinkBuilder, MixerDeviceSink, Player};

use super::output_stream::OutputStream;
use super::TrackDecoder;
use crate::errors::AppError;

/// An open rodio stream on the default device and the player feeding it. Never leaves the
/// `dropify-audio` thread.
pub(super) struct RodioStream {
    sink: MixerDeviceSink,
    player: Player,
    amplitude: f32,
    failed: Arc<AtomicBool>,
}

impl RodioStream {
    /// Glitches the stream survives on its own: an underrun, a reroute to a new default
    /// device, or a refused real-time priority.
    const RECOVERABLE: [CpalErrorKind; 3] = [
        CpalErrorKind::Xrun,
        CpalErrorKind::DeviceChanged,
        CpalErrorKind::RealtimeDenied,
    ];

    pub(super) fn open_default() -> Result<Self, AppError> {
        let failed = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&failed);
        let mut sink = DeviceSinkBuilder::from_default_device()
            .and_then(|builder| {
                builder
                    .with_error_callback(move |error| Self::on_error(&flag, &error))
                    .open_stream()
            })
            .map_err(|error| AppError::Internal(format!("no audio output: {error}")))?;
        sink.log_on_drop(false);
        let player = Self::new_player(&sink, 1.0);
        Ok(Self {
            sink,
            player,
            amplitude: 1.0,
            failed,
        })
    }

    /// Runs on cpal's callback thread: only flags the failure for the engine to act on.
    fn on_error(failed: &AtomicBool, error: &CpalError) {
        if Self::RECOVERABLE.contains(&error.kind()) {
            tracing::debug!("audio stream glitch: {error}");
        } else {
            tracing::warn!("audio device lost: {error}");
            failed.store(true, Ordering::SeqCst);
        }
    }

    fn new_player(sink: &MixerDeviceSink, amplitude: f32) -> Player {
        let player = Player::connect_new(sink.mixer());
        player.pause();
        player.set_volume(amplitude);
        player
    }
}

impl OutputStream for RodioStream {
    fn append(&mut self, source: TrackDecoder) {
        self.player.append(source);
    }

    fn play(&mut self) {
        self.player.play();
    }

    fn pause(&mut self) {
        self.player.pause();
    }

    /// A fresh player instead of `Player::clear`, which waits on the audio callback.
    fn clear(&mut self) {
        self.player = Self::new_player(&self.sink, self.amplitude);
    }

    fn set_amplitude(&mut self, amplitude: f32) {
        self.amplitude = amplitude;
        self.player.set_volume(amplitude);
    }

    fn position(&self) -> Duration {
        self.player.get_pos()
    }

    fn queued(&self) -> usize {
        self.player.len()
    }

    fn has_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    fn on_tick(&mut self) {}
}
