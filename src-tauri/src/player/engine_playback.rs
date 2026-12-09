use std::path::PathBuf;

use tracing::warn;

use super::engine_events::EngineEvents;
use super::engine_track::EngineTrack;
use super::next_track::NextTrack;
use super::output_device::OutputDevice;
use super::volume_curve::VolumeCurve;
use super::TrackDecoder;
use crate::constants::timing::{OUTPUT_IDLE_RELEASE_TICKS, PRELOAD_BEFORE_END};
use crate::errors::AppError;
use crate::types::{EngineCommand, EngineEvent};

/// The playback state of the audio engine thread: what plays, what follows it, and the output
/// it plays on. Acts on one command or one clock tick at a time.
pub(super) struct EnginePlayback {
    device: OutputDevice,
    events: EngineEvents,
    current: Option<EngineTrack>,
    /// The current track's decoder while no stream is open to take it.
    staged: Option<TrackDecoder>,
    next: NextTrack,
    playing: bool,
    /// Ticks the open stream has spent without playing.
    idle_ticks: u32,
}

impl EnginePlayback {
    pub(super) fn new(device: OutputDevice, events: EngineEvents) -> Self {
        Self {
            device,
            events,
            current: None,
            staged: None,
            next: NextTrack::default(),
            playing: false,
            idle_ticks: 0,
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
            EngineCommand::Preload(path) => self.preload(path),
            EngineCommand::Stop => self.stop(),
            EngineCommand::Shutdown => {}
        }
    }

    /// One interval of the engine clock: notice a lost device or a track change, queue the
    /// next track when due, report the position, and release an output left idle.
    pub(super) fn on_tick(&mut self) {
        self.device.on_tick();
        if self.device.has_failed() {
            self.lose_device();
        } else if self.playing {
            if self.follow_queue() {
                self.preload_if_due();
                self.report_position();
            }
        } else {
            self.count_idle_tick();
        }
    }

    /// Acknowledges the load first, so the player can tell its events from older ones. A
    /// start past the real end ends the track instead of failing it.
    fn load(&mut self, path: PathBuf, start_ms: u64) {
        self.stop();
        self.events.send(EngineEvent::Loaded);
        match EngineTrack::open_at(path, start_ms) {
            Ok(Some((track, decoder))) => {
                self.current = Some(track);
                self.stage(decoder);
            }
            Ok(None) => self.events.send(EngineEvent::Finished),
            Err(error) => self.events.send(EngineEvent::Error(error)),
        }
    }

    /// Opens the output if needed and plays. An output that cannot open is a device problem,
    /// not the track's: the track stays loaded for the next `Play`.
    fn play(&mut self) {
        if self.current.is_none() {
            return;
        }
        if let Err(error) = self.device.open() {
            warn!(%error, "cannot open the audio output");
            self.events.send(EngineEvent::DeviceLost);
            return;
        }
        self.attach_staged();
        self.device.play();
        self.playing = true;
        self.idle_ticks = 0;
        self.preload_if_due();
    }

    /// Pauses the track really playing: a hand-over made since the last tick is taken first,
    /// so a later idle release keeps that track.
    fn pause(&mut self) {
        self.sync_with_stream();
        self.device.pause();
        self.playing = false;
    }

    /// Rebuilds the current track's decoder at the new position (never a seek inside the
    /// output's realtime callback). At or past the end, the track ends as if played out.
    fn seek(&mut self, position_ms: u64) {
        self.sync_with_stream();
        let Some(current) = self.current.as_ref() else {
            return;
        };
        let rebuilt = if current.is_end(position_ms) {
            Ok(false)
        } else {
            self.rebuild_at(position_ms)
        };
        match rebuilt {
            Ok(true) => {
                self.preload_if_due();
                self.report_position();
            }
            Ok(false) => self.end_now(),
            Err(error) => self.fail(error),
        }
    }

    /// A different next track replaces one already queued: the stream is rebuilt at the
    /// current position without it, and the new one queued if due.
    fn preload(&mut self, path: Option<PathBuf>) {
        self.sync_with_stream();
        if self.next.set(path) {
            match self.rebuild_at(self.position_ms()) {
                Ok(true) => {}
                Ok(false) => return self.end_now(),
                Err(error) => return self.fail(error),
            }
        }
        self.preload_if_due();
    }

    fn stop(&mut self) {
        self.device.clear();
        self.device.pause();
        self.current = None;
        self.staged = None;
        self.next.clear();
        self.playing = false;
    }

    /// Replaces what the stream holds with the current track from `position_ms`. `Ok(false)`
    /// when no audio is left there.
    fn rebuild_at(&mut self, position_ms: u64) -> Result<bool, AppError> {
        let Some(current) = self.current.as_mut() else {
            return Ok(true);
        };
        let Some(decoder) = current.reopen_at(position_ms)? else {
            return Ok(false);
        };
        self.device.clear();
        self.next.unqueue();
        self.stage(decoder);
        if self.playing {
            self.device.play();
        }
        Ok(true)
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
            let expected = 1 + usize::from(self.next.is_queued());
            if self.device.queued() >= expected {
                return true;
            }
            match self.next.take_queued() {
                Some(next) => self.start_queued(next),
                None => {
                    self.end_current();
                    return self.current.is_some();
                }
            }
        }
    }

    /// Catches up with a hand-over the output already made between ticks, so a command acts
    /// on the track that is really playing.
    fn sync_with_stream(&mut self) {
        if self.device.is_open() {
            self.follow_queue();
        }
    }

    /// Ends the current track at once, dropping whatever the stream still holds.
    fn end_now(&mut self) {
        self.device.clear();
        self.next.unqueue();
        self.end_current();
    }

    fn start_queued(&mut self, next: EngineTrack) {
        let path = next.path().to_path_buf();
        self.current = Some(next);
        self.events.send(EngineEvent::NextStarted(path));
    }

    /// The current track is over and the stream holds nothing of it: start the next track
    /// from its path, or finish.
    fn end_current(&mut self) {
        let Some(path) = self.next.take_path() else {
            self.stop();
            self.events.send(EngineEvent::Finished);
            return;
        };
        self.events.send(EngineEvent::NextStarted(path.clone()));
        match EngineTrack::open(path) {
            Ok((track, decoder)) => {
                self.current = Some(track);
                self.stage(decoder);
                if self.playing {
                    self.device.play();
                }
            }
            Err(error) => self.fail(error),
        }
    }

    /// Queues the next track behind the current one once less than the preload time is left,
    /// so the stream runs from one into the other (FR-005-9). A track that cannot open is not
    /// queued; it is opened, and its error reported, when the current one ends.
    fn preload_if_due(&mut self) {
        if !self.device.is_open() || !self.next.is_due() || !self.is_near_end() {
            return;
        }
        let Some(path) = self.next.path().map(PathBuf::from) else {
            return;
        };
        match EngineTrack::open(path) {
            Ok((track, decoder)) => {
                self.device.append(decoder);
                self.next.queue(track);
            }
            Err(error) => {
                warn!(%error, "cannot preload the next track");
                self.next.mark_unopenable();
            }
        }
    }

    fn is_near_end(&self) -> bool {
        self.current
            .as_ref()
            .and_then(|current| current.remaining(self.device.position()))
            .is_some_and(|left| left <= PRELOAD_BEFORE_END)
    }

    /// The device went away: pause and release it, ready to resume on the default device at
    /// the next `Play` (FR-005-14). Nothing is reported when nothing was loaded.
    fn lose_device(&mut self) {
        self.sync_with_stream();
        self.playing = false;
        if self.current.is_some() {
            self.events.send(EngineEvent::DeviceLost);
        }
        self.release_output();
    }

    fn count_idle_tick(&mut self) {
        if !self.device.is_open() {
            return;
        }
        self.idle_ticks += 1;
        if self.idle_ticks >= OUTPUT_IDLE_RELEASE_TICKS {
            self.release_output();
        }
    }

    /// Closes the stream and keeps a decoder of the current track at its position, for the
    /// next `Play` to hand to a new stream. The next track is queued again then.
    fn release_output(&mut self) {
        let position_ms = self.position_ms();
        self.device.close();
        self.idle_ticks = 0;
        self.next.unqueue();
        let Some(current) = self.current.as_mut() else {
            return;
        };
        // Nothing staged when no audio is left: the next `Play` ends the track.
        match current.reopen_at(position_ms) {
            Ok(decoder) => self.staged = decoder,
            Err(error) => self.fail(error),
        }
    }

    fn fail(&mut self, error: AppError) {
        self.stop();
        self.events.send(EngineEvent::Error(error));
    }

    fn report_position(&self) {
        self.events.send(EngineEvent::Position(self.position_ms()));
    }

    /// The current track's position; a decoder still waiting for a stream has not moved.
    fn position_ms(&self) -> u64 {
        let played = if self.staged.is_some() {
            Default::default()
        } else {
            self.device.position()
        };
        self.current
            .as_ref()
            .map_or(0, |current| current.position_ms(played))
    }
}
