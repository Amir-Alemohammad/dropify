use std::path::Path;
use std::sync::Arc;

use crossbeam_channel::Sender;

use super::changed_tracks_publisher::ChangedTracksPublisher;
use super::effect_runner::EffectRunner;
use super::engine_listener::EngineListener;
use super::error_mark_writer::ErrorMarkWriter;
use super::play_history::PlayHistory;
use super::player_controls::PlayerControls;
use super::player_effects::PlayerEffects;
use super::player_session::PlayerSession;
use super::player_shared::PlayerShared;
use super::session_autosave::SessionAutosave;
use super::session_keeper::SessionKeeper;
use super::track_locator::TrackLocator;
use super::track_navigator::TrackNavigator;
use super::volume_saver::VolumeSaver;
use super::{AudioEngine, PlayQueue, PlayerDeps, PlayerStateStore};
use crate::errors::AppError;
use crate::library::TrackRepository;
use crate::types::{EngineCommand, PlayContext, PlayerState, QueueSnapshot, RepeatMode, TrackId};

/// The player as the commands see it, and the only owner of playback state (FR-005-1, P5).
/// Changes go through one lock that is never held while the engine is told, the database is
/// written or an event is sent; an engine listener thread follows what the engine reports.
/// Each call returns once its engine commands are sent and its events emitted.
pub struct PlayerService {
    shared: Arc<PlayerShared>,
    engine: Sender<EngineCommand>,
    keeper: Arc<SessionKeeper>,
    /// Dropping it ends the autosave thread.
    _autosave: Sender<()>,
    /// Tells the volume saver of a volume or mute change; dropping it ends that thread.
    volume_changed: Sender<()>,
}

impl PlayerService {
    /// Starts the audio engine on `deps.output` and the thread that follows it.
    pub fn start(deps: PlayerDeps) -> Self {
        let (engine, events) = AudioEngine::spawn(deps.output);
        let locator = TrackLocator::new(TrackRepository::new(deps.db.clone()), deps.settings);
        let store = PlayerStateStore::new(deps.db.clone());
        let session = PlayerSession::new(PlayQueue::new(deps.rng), TrackNavigator::new(locator));
        let publisher = ChangedTracksPublisher::new(deps.catalog, deps.events.clone());
        let runner = EffectRunner::new(
            engine.clone(),
            PlayHistory::new(deps.db.clone(), deps.clock),
            ErrorMarkWriter::new(TrackRepository::new(deps.db), publisher.clone()),
            publisher,
            deps.events,
        );
        let shared = Arc::new(PlayerShared::new(session, runner));
        EngineListener::spawn(shared.clone(), events);
        let keeper = Arc::new(SessionKeeper::new(shared.clone(), store));
        let autosave = SessionAutosave::spawn(keeper.clone(), deps.autosave_ticks);
        let volume_changed = VolumeSaver::spawn(keeper.clone(), deps.volume_save_ticks);
        Self {
            shared,
            engine,
            keeper,
            _autosave: autosave,
            volume_changed,
        }
    }

    /// Brings back the session saved on quit: the track held paused at its position, with its
    /// queue, shuffle, repeat and volume. Nothing plays (FR-005-16).
    pub fn restore(&self) {
        self.keeper.restore();
    }

    /// Saves the session for the next start; called on quit.
    pub fn save(&self) {
        self.keeper.save();
    }

    /// Saves the session only while playing; what the autosave thread does every 15 s.
    pub fn save_if_playing(&self) {
        self.keeper.save_if_playing();
    }

    pub fn play_context(
        &self,
        context: PlayContext,
        start: TrackId,
    ) -> Result<PlayerState, AppError> {
        self.state_after(|session, effects| {
            PlayerControls::play_context(session, context, start, effects)
        })
    }

    /// Plays a file outside the library on its own; it is never stored or recorded (used by
    /// spec 010 to open a file from the file manager).
    pub fn play_external(&self, path: &Path) -> Result<PlayerState, AppError> {
        let track = TrackLocator::external(path)?;
        self.state_after(|session, effects| PlayerControls::play_external(session, track, effects))
    }

    pub fn toggle_play(&self) -> Result<PlayerState, AppError> {
        self.state_after(PlayerControls::toggle_play)
    }

    /// Plays or pauses the current track and makes `context` its list (the row clicked).
    pub fn toggle_play_in_context(&self, context: PlayContext) -> Result<PlayerState, AppError> {
        self.state_after(|session, effects| {
            PlayerControls::toggle_in_context(session, context, effects)
        })
    }

    pub fn play(&self) -> Result<PlayerState, AppError> {
        self.state_after(PlayerControls::play)
    }

    pub fn pause(&self) -> Result<PlayerState, AppError> {
        self.state_after(|session, effects| {
            session.pause(effects);
            Ok(())
        })
    }

    pub fn next(&self) -> Result<PlayerState, AppError> {
        self.state_after(PlayerControls::next)
    }

    pub fn previous(&self) -> Result<PlayerState, AppError> {
        self.state_after(PlayerControls::previous)
    }

    pub fn seek(&self, position_ms: u64) -> Result<PlayerState, AppError> {
        self.state_after(|session, effects| {
            session.seek(position_ms, effects);
            Ok(())
        })
    }

    /// Volume 0-100 (FR-005-10); anything higher is refused.
    pub fn set_volume(&self, volume: u8) -> Result<PlayerState, AppError> {
        let state = self.state_after(|session, effects| session.set_volume(volume, effects))?;
        self.volume_was_changed();
        Ok(state)
    }

    pub fn toggle_mute(&self) -> Result<PlayerState, AppError> {
        let state = self.state_after(|session, effects| {
            session.toggle_mute(effects);
            Ok(())
        })?;
        self.volume_was_changed();
        Ok(state)
    }

    /// Starts the short wait before the session is saved (R105). A send fails only if the
    /// saver thread could not start; then the level is still saved on quit.
    fn volume_was_changed(&self) {
        let _ = self.volume_changed.send(());
    }

    pub fn set_shuffle(&self, shuffle: bool) -> Result<PlayerState, AppError> {
        self.state_after(|session, effects| PlayerControls::set_shuffle(session, shuffle, effects))
    }

    /// Off, then All, then One, then Off again.
    pub fn cycle_repeat(&self) -> Result<PlayerState, AppError> {
        self.state_after(PlayerControls::cycle_repeat)
    }

    /// Sets the repeat mode in one change (MPRIS `LoopStatus`).
    pub fn set_repeat(&self, repeat: RepeatMode) -> Result<PlayerState, AppError> {
        self.state_after(|session, effects| PlayerControls::set_repeat(session, repeat, effects))
    }

    pub fn play_next(&self, ids: Vec<TrackId>) -> Result<QueueSnapshot, AppError> {
        self.queue_after(|session, effects| PlayerControls::play_next(session, &ids, effects))
    }

    pub fn enqueue(&self, ids: Vec<TrackId>) -> Result<QueueSnapshot, AppError> {
        self.queue_after(|session, effects| PlayerControls::enqueue(session, &ids, effects))
    }

    pub fn remove_up_next(&self, index: usize) -> Result<QueueSnapshot, AppError> {
        self.queue_after(|session, effects| PlayerControls::remove_up_next(session, index, effects))
    }

    pub fn move_up_next(&self, from: usize, to: usize) -> Result<QueueSnapshot, AppError> {
        self.queue_after(|session, effects| {
            PlayerControls::move_up_next(session, from, to, effects)
        })
    }

    pub fn clear_up_next(&self) -> Result<QueueSnapshot, AppError> {
        self.queue_after(PlayerControls::clear_up_next)
    }

    pub fn jump_to(&self, index: usize) -> Result<QueueSnapshot, AppError> {
        self.queue_after(|session, effects| PlayerControls::jump_to(session, index, effects))
    }

    pub fn get_player_state(&self) -> Result<PlayerState, AppError> {
        Ok(self.shared.read(PlayerSession::state))
    }

    pub fn get_queue(&self) -> Result<QueueSnapshot, AppError> {
        Ok(self.shared.read(PlayerSession::queue_snapshot))
    }

    fn state_after(
        &self,
        change: impl FnOnce(&mut PlayerSession, &mut PlayerEffects) -> Result<(), AppError>,
    ) -> Result<PlayerState, AppError> {
        self.shared.change(|session, effects| {
            change(session, effects)?;
            Ok(session.state())
        })
    }

    fn queue_after(
        &self,
        change: impl FnOnce(&mut PlayerSession, &mut PlayerEffects) -> Result<(), AppError>,
    ) -> Result<QueueSnapshot, AppError> {
        self.shared.change(|session, effects| {
            change(session, effects)?;
            Ok(session.queue_snapshot())
        })
    }
}

/// The engine thread ends at `Shutdown`; the listener ends with it.
impl Drop for PlayerService {
    fn drop(&mut self) {
        let _ = self.engine.send(EngineCommand::Shutdown);
    }
}
