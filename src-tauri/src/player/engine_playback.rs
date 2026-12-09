use std::path::PathBuf;

use crossbeam_channel::Sender;
use tracing::warn;

use super::engine_track::EngineTrack;
use super::output_device::OutputDevice;
use super::volume_curve::VolumeCurve;
use super::TrackDecoder;
use crate::constants::timing::PRELOAD_BEFORE_END;
use crate::errors::AppError;
use crate::types::{EngineCommand, EngineEvent};

/// The playback state of the audio engine thread: what plays, what is queued behind it, and
/// the output it plays on. Acts on one command or one clock tick at a time.
pub(super) struct EnginePlayback {
    device: OutputDevice,
    events: Sender<EngineEvent>,
    current: Option<EngineTrack>,
    /// The current track's decoder while no stream is open to take it.
    staged: Option<TrackDecoder>,
    /// The track to queue behind the current one once it nears its end.
    next_path: Option<PathBuf>,
    /// The track queued behind the current one on the stream.
    next: Option<EngineTrack>,
    playing: bool,
}

impl EnginePlayback {
    pub(super) fn new(device: OutputDevice, events: Sender<EngineEvent>) -> Self {
        Self {
            device,
            events,
            current: None,
            staged: None,
            next_path: None,
            next: None,
            playing: false,
        }
    }

    pub(super) fn device(&self) -> &OutputDevice {
        &self.device
    }

    /// Acts on `command`. `Shutdown` is the loop's to handle.
    pub(super) fn handle(&mut self, command: EngineCommand) {
        match command {
            EngineCommand::Load { path, start_ms } => self.load(path, start_ms),
            EngineCommand::Play => self.play(),
            EngineCommand::Pause => self.pause(),
            EngineCommand::Seek(position_ms) => self.seek(position_ms),
            EngineCommand::SetVolume(level) => {
                self.device.set_amplitude(VolumeCurve::amplitude(level));
            }
            EngineCommand::Preload(path) => self.next_path = path,
            EngineCommand::Stop => self.stop(),
            EngineCommand::Shutdown => {}
        }
    }

    /// One interval of the engine clock: notice a lost device or a track change, queue the
    /// next track when due, and report the position.
    pub(super) fn on_tick(&mut self) {
        self.device.on_tick();
        if self.device.has_failed() {
            self.lose_device();
            return;
        }
        if self.playing && self.follow_queue() {
            self.preload_if_due();
            self.report_position();
        }
    }

    fn load(&mut self, path: PathBuf, start_ms: u64) {
        self.stop();
        match EngineTrack::open(path, start_ms) {
            Ok((track, decoder)) => {
                self.current = Some(track);
                self.stage(decoder);
            }
            Err(error) => self.send(EngineEvent::Error(error.to_string())),
        }
    }

    fn play(&mut self) {
        if self.current.is_none() {
            return;
        }
        if let Err(error) = self.device.open() {
            self.fail(error);
            return;
        }
        self.attach_staged();
        self.device.play();
        self.playing = true;
    }

    fn pause(&mut self) {
        self.device.pause();
        self.playing = false;
    }

    /// Rebuilds the current track's decoder at the new position (never a seek inside the
    /// output's realtime callback) and replaces what the stream holds with it.
    fn seek(&mut self, position_ms: u64) {
        let Some(current) = self.current.as_mut() else {
            return;
        };
        match current.reopen_at(position_ms) {
            Ok(decoder) => {
                self.device.clear();
                self.next = None;
                self.stage(decoder);
                if self.playing {
                    self.device.play();
                }
                self.report_position();
            }
            Err(error) => self.fail(error),
        }
    }

    fn stop(&mut self) {
        self.device.clear();
        self.device.pause();
        self.current = None;
        self.staged = None;
        self.next_path = None;
        self.next = None;
        self.playing = false;
    }

    /// Hands `decoder` to the stream, or keeps it until a stream opens.
    fn stage(&mut self, decoder: TrackDecoder) {
        self.staged = Some(decoder);
        self.attach_staged();
    }

    fn attach_staged(&mut self) {
        if self.device.is_open() {
            if let Some(decoder) = self.staged.take() {
                self.device.append(decoder);
            }
        }
    }

    /// Moves past tracks the stream finished. Returns true while a track still plays.
    fn follow_queue(&mut self) -> bool {
        loop {
            let Some(current) = self.current.as_ref() else {
                return false;
            };
            if let Some(error) = current.take_failure() {
                self.fail(error);
                return false;
            }
            let expected = 1 + usize::from(self.next.is_some());
            if self.device.queued() >= expected {
                return true;
            }
            match self.next.take() {
                Some(next) => {
                    self.current = Some(next);
                    self.send(EngineEvent::NextStarted);
                }
                None => {
                    self.stop();
                    self.send(EngineEvent::Finished);
                    return false;
                }
            }
        }
    }

    /// Queues the preloaded track behind the current one once less than the preload time is
    /// left, so the stream runs from one into the other (FR-005-9). A track that cannot open is
    /// left out; it fails again, and is reported, when it is loaded on its own.
    fn preload_if_due(&mut self) {
        if self.next.is_some() || !self.is_near_end() {
            return;
        }
        let Some(path) = self.next_path.take() else {
            return;
        };
        match EngineTrack::open(path, 0) {
            Ok((track, decoder)) => {
                self.device.append(decoder);
                self.next = Some(track);
            }
            Err(error) => warn!(%error, "cannot preload the next track"),
        }
    }

    fn is_near_end(&self) -> bool {
        self.current
            .as_ref()
            .and_then(|current| current.remaining(self.device.position()))
            .is_some_and(|left| left <= PRELOAD_BEFORE_END)
    }

    /// The device went away: pause, drop the stream, and keep a decoder at the current
    /// position for the next `Play` to resume on the default device (FR-005-14).
    fn lose_device(&mut self) {
        let position_ms = self.position_ms();
        self.device.close();
        self.playing = false;
        self.next = None;
        self.send(EngineEvent::DeviceLost);
        let Some(current) = self.current.as_mut() else {
            return;
        };
        match current.reopen_at(position_ms) {
            Ok(decoder) => self.staged = Some(decoder),
            Err(error) => self.fail(error),
        }
    }

    fn fail(&mut self, error: AppError) {
        self.stop();
        self.send(EngineEvent::Error(error.to_string()));
    }

    fn report_position(&self) {
        self.send(EngineEvent::Position(self.position_ms()));
    }

    fn position_ms(&self) -> u64 {
        self.current
            .as_ref()
            .map_or(0, |current| current.position_ms(self.device.position()))
    }

    /// Nobody listening means the player is gone; the loop ends on its own at `Shutdown` or
    /// when the command channel closes.
    fn send(&self, event: EngineEvent) {
        let _ = self.events.send(event);
    }
}
