use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;

use tracing::warn;

use super::TrayPlayer;
use crate::constants::threads::TRAY_PLAYBACK_THREAD_NAME;
use crate::types::PlaybackCommand;

/// Runs the tray's playback requests on a thread of their own, in the order they were made,
/// so a click never waits for the player on the GTK main thread. Failures are logged.
pub struct TrayPlayback {
    commands: Option<Sender<PlaybackCommand>>,
}

impl TrayPlayback {
    pub fn start(player: Arc<dyn TrayPlayer>) -> Self {
        let (commands, receiver) = mpsc::channel::<PlaybackCommand>();
        let spawned = thread::Builder::new()
            .name(TRAY_PLAYBACK_THREAD_NAME.to_owned())
            .spawn(move || {
                for command in receiver {
                    if let Err(error) = player.run(command) {
                        warn!(%error, ?command, "the tray cannot control the player");
                    }
                }
            });
        if let Err(error) = &spawned {
            warn!(%error, "cannot start the tray playback thread");
        }
        Self {
            commands: spawned.is_ok().then_some(commands),
        }
    }

    /// Queues `command` and returns at once.
    pub fn submit(&self, command: PlaybackCommand) {
        if let Some(commands) = &self.commands {
            if commands.send(command).is_err() {
                warn!(?command, "the tray playback thread has ended");
            }
        }
    }
}
