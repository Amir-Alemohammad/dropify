use std::thread;

use crossbeam_channel::{bounded, select_biased, unbounded, Receiver, Sender};
use tracing::warn;

use super::audio_output::AudioOutput;
use super::engine_events::EngineEvents;
use super::engine_playback::EnginePlayback;
use super::output_device::OutputDevice;
use crate::constants::limits::ENGINE_EVENT_CAPACITY;
use crate::constants::threads::AUDIO_THREAD_NAME;
use crate::types::{EngineCommand, EngineEvent};

/// The thread that owns the audio output. Every rodio and cpal object is made, used and
/// dropped on it; other threads talk to it only through the two channels.
pub struct AudioEngine {
    playback: EnginePlayback,
    commands: Receiver<EngineCommand>,
}

impl AudioEngine {
    /// Starts the `dropify-audio` thread playing on `output`. Returns the channel for commands
    /// and the channel events come back on. Both disconnect if the thread cannot start.
    ///
    /// Commands are unbounded: they come from the player at the pace of the owner's clicks and
    /// the engine takes each one at once, so a sender never has to wait. Events are bounded;
    /// position updates are dropped when the player falls behind.
    ///
    /// The consumer must keep draining events: every event other than `Position` waits for
    /// room, so a consumer that stops reading (or blocks on a lock held by a thread waiting on
    /// this engine) stalls the engine thread after the channel fills. Sound already queued
    /// keeps playing.
    ///
    /// Every `Load` is answered with `Loaded` before anything about the new track, so the
    /// consumer can drop events still queued about what played before.
    pub fn spawn(output: Box<dyn AudioOutput>) -> (Sender<EngineCommand>, Receiver<EngineEvent>) {
        let (command_sender, commands) = unbounded();
        let (event_sender, events) = bounded(ENGINE_EVENT_CAPACITY);
        let spawned = thread::Builder::new()
            .name(AUDIO_THREAD_NAME.to_owned())
            .spawn(move || {
                let device = OutputDevice::new(output);
                let playback = EnginePlayback::new(device, EngineEvents::new(event_sender));
                Self { playback, commands }.run();
            });
        if let Err(error) = spawned {
            warn!(%error, "cannot start the audio thread");
        }
        (command_sender, events)
    }

    /// Waits for a command or a clock tick, commands first, until `Shutdown` or until every
    /// command sender is gone.
    fn run(mut self) {
        let ticks = self.playback.device().ticker();
        loop {
            select_biased! {
                recv(self.commands) -> command => match command {
                    Ok(EngineCommand::Shutdown) | Err(_) => return,
                    Ok(command) => self.playback.handle(command),
                },
                recv(ticks) -> _ => self.playback.on_tick(),
            }
        }
    }
}
