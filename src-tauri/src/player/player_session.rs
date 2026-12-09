use std::collections::HashSet;

use super::engine_sync::EngineSync;
use super::failure_counter::FailureCounter;
use super::now_playing::NowPlaying;
use super::player_effects::PlayerEffects;
use super::track_navigator::TrackNavigator;
use super::volume_setting::VolumeSetting;
use super::PlayQueue;
use crate::constants::limits::QUEUE_SNAPSHOT_THEN_LIMIT;
use crate::errors::AppError;
use crate::types::{
    EngineCommand, LocatedTrack, PlayerState, QueueSnapshot, SavedSession, TrackId,
};

/// The playback state the player owns (FR-005-1): the queue, the track held, playing or not,
/// position, volume, and what the engine has been told. Every change records what it asks of
/// the engine, the database and the UI in a [`PlayerEffects`]; nothing here does I/O except
/// looking tracks up.
pub(super) struct PlayerSession {
    queue: PlayQueue,
    navigator: TrackNavigator,
    now: Option<NowPlaying>,
    playing: bool,
    position_ms: u64,
    volume: VolumeSetting,
    failures: FailureCounter,
    engine: EngineSync,
}

impl PlayerSession {
    pub(super) fn new(queue: PlayQueue, navigator: TrackNavigator) -> Self {
        Self {
            queue,
            navigator,
            now: None,
            playing: false,
            position_ms: 0,
            volume: VolumeSetting::default(),
            failures: FailureCounter::default(),
            engine: EngineSync::default(),
        }
    }

    pub(super) fn state(&self) -> PlayerState {
        let track = self.current_track();
        PlayerState {
            current: track.and_then(|track| track.id),
            playing: self.playing,
            position_ms: self.position_ms,
            duration_ms: track.map_or(0, |track| track.duration_ms),
            volume: self.volume.level(),
            muted: self.volume.is_muted(),
            shuffle: self.queue.shuffle(),
            repeat: self.queue.repeat(),
            context_label: self.context_label(),
        }
    }

    pub(super) fn queue_snapshot(&self) -> QueueSnapshot {
        self.queue.snapshot(QUEUE_SNAPSHOT_THEN_LIMIT)
    }

    /// What to keep for the next start: the library track held, its position and the queue.
    /// Nothing while no library track is held, so an earlier save is not overwritten.
    pub(super) fn saved_session(&self) -> Option<SavedSession> {
        let id = self.current_track()?.id?;
        let (order, order_cursor) = self.queue.play_order();
        Some(SavedSession {
            current_track_id: Some(id),
            position_ms: self.position_ms,
            context: self.queue.context().clone(),
            up_next: self.queue.up_next().to_vec(),
            order: order.to_vec(),
            order_cursor,
            shuffle: self.queue.shuffle(),
            repeat: self.queue.repeat(),
            volume: self.volume.level(),
            muted: self.volume.is_muted(),
        })
    }

    /// Takes the state and queue snapshots the change in `effects` calls for.
    pub(super) fn publish(&self, effects: &mut PlayerEffects) {
        effects.publish(|| self.state(), || self.queue_snapshot());
    }

    pub(super) fn queue_mut(&mut self) -> &mut PlayQueue {
        &mut self.queue
    }

    pub(super) fn current_track(&self) -> Option<&LocatedTrack> {
        self.now.as_ref().map(NowPlaying::track)
    }

    /// True while a file outside the library plays; it plays alone.
    pub(super) fn is_external(&self) -> bool {
        self.current_track().is_some_and(|track| track.id.is_none())
    }

    pub(super) fn is_playing(&self) -> bool {
        self.playing
    }

    pub(super) fn position_ms(&self) -> u64 {
        self.position_ms
    }

    /// The next playable track; `auto` when the current one ended by itself.
    pub(super) fn next_playable(&mut self, auto: bool) -> Result<Option<LocatedTrack>, AppError> {
        let found = self.navigator.next(&mut self.queue, auto)?;
        Ok(self.unless_none_found(found))
    }

    /// `candidate`, just chosen in the queue, or the first playable track after it.
    pub(super) fn settle(
        &mut self,
        candidate: Option<TrackId>,
    ) -> Result<Option<LocatedTrack>, AppError> {
        let found = self.navigator.settle(&mut self.queue, candidate)?;
        Ok(self.unless_none_found(found))
    }

    /// Hands `track` to the engine at `start_ms`, playing if the player plays. The track held
    /// before counts as played.
    pub(super) fn load(
        &mut self,
        track: LocatedTrack,
        start_ms: u64,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        self.end_play(effects);
        effects.command(EngineCommand::Load {
            path: track.path.clone(),
            start_ms,
        });
        self.engine.load_sent();
        if self.playing {
            effects.command(EngineCommand::Play);
        }
        self.hold(track, start_ms, effects);
        self.refresh_preload(effects)
    }

    /// The engine moved on to `track` by itself (gapless hand-over).
    pub(super) fn take_over(
        &mut self,
        track: LocatedTrack,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        self.end_play(effects);
        self.hold(track, 0, effects);
        self.refresh_preload(effects)
    }

    /// Tells the engine what follows the current track, after anything that may change it.
    pub(super) fn refresh_preload(&mut self, effects: &mut PlayerEffects) -> Result<(), AppError> {
        if !self.engine.has_track() {
            return Ok(());
        }
        let next = if self.is_external() {
            None
        } else {
            self.peek_dropping_missing(effects)?
        };
        effects.command(EngineCommand::Preload(next.map(|track| track.path)));
        Ok(())
    }

    /// Plays from the held position: the engine holds the track, or it is loaded again there.
    pub(super) fn resume(&mut self, effects: &mut PlayerEffects) -> Result<(), AppError> {
        let Some(track) = self.current_track().cloned() else {
            return Ok(());
        };
        self.set_playing(true, effects);
        if self.engine.has_track() {
            effects.command(EngineCommand::Play);
            return Ok(());
        }
        self.load(track, self.position_ms, effects)
    }

    pub(super) fn pause(&mut self, effects: &mut PlayerEffects) {
        if self.engine.has_track() {
            effects.command(EngineCommand::Pause);
        }
        self.set_playing(false, effects);
    }

    pub(super) fn set_playing(&mut self, playing: bool, effects: &mut PlayerEffects) {
        self.playing = playing;
        effects.state_changed();
    }

    /// Moves the held track to `position_ms`. A track the engine does not hold starts there
    /// at the next play.
    pub(super) fn seek(&mut self, position_ms: u64, effects: &mut PlayerEffects) {
        let Some(now) = self.now.as_mut() else {
            return;
        };
        now.jump();
        if self.engine.has_track() {
            effects.command(EngineCommand::Seek(position_ms));
            self.position_ms = position_ms;
        } else {
            self.position_ms = position_ms.min(now.track().duration_ms);
        }
        effects.state_changed();
    }

    /// The engine reported where the playing track is.
    pub(super) fn hear(&mut self, position_ms: u64, effects: &mut PlayerEffects) {
        self.position_ms = position_ms;
        if let Some(now) = self.now.as_mut() {
            now.hear(position_ms);
        }
        effects.report_position(position_ms);
    }

    /// Sets the level; changing the volume while muted unmutes.
    pub(super) fn set_volume(
        &mut self,
        level: u8,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        self.volume.set_level(level)?;
        self.volume.set_muted(false);
        self.send_volume(effects);
        Ok(())
    }

    /// Sets the volume and mute of a saved session.
    pub(super) fn restore_volume(
        &mut self,
        level: u8,
        muted: bool,
        effects: &mut PlayerEffects,
    ) -> Result<(), AppError> {
        self.volume.set_level(level)?;
        self.volume.set_muted(muted);
        self.send_volume(effects);
        Ok(())
    }

    pub(super) fn toggle_mute(&mut self, effects: &mut PlayerEffects) {
        self.volume.toggle_mute();
        self.send_volume(effects);
    }

    /// Stops the engine and the player at the start of the held track.
    pub(super) fn halt(&mut self, effects: &mut PlayerEffects) {
        if self.engine.has_track() {
            effects.command(EngineCommand::Stop);
        }
        self.engine_stopped();
        self.end_play(effects);
        self.stop(effects);
    }

    /// The player stops at the start of the held track; the engine is already idle.
    pub(super) fn stop(&mut self, effects: &mut PlayerEffects) {
        self.playing = false;
        self.position_ms = 0;
        self.failures.reset();
        effects.queue_changed();
    }

    /// Lets go of a file outside the library once it is over.
    pub(super) fn release_external(&mut self) {
        if self.is_external() {
            self.now = None;
        }
    }

    /// The held track ended or was left: its play is recorded.
    pub(super) fn end_play(&mut self, effects: &mut PlayerEffects) {
        if let Some(now) = self.now.as_mut() {
            effects.record_play(now.take_play());
        }
    }

    /// True when the held library track is gone (its row or its file), after dropping it from
    /// the queue. Such a track is skipped without a word (FR-005-13).
    pub(super) fn drop_vanished_current(&mut self) -> Result<bool, AppError> {
        let Some(id) = self.current_track().and_then(|track| track.id) else {
            return Ok(false);
        };
        if self.navigator.is_present(id)? {
            return Ok(false);
        }
        self.queue.skip_missing(&HashSet::from([id]));
        Ok(true)
    }

    /// The held track failed: it is not a play. True when too many failed in a row.
    pub(super) fn count_failure(&mut self) -> bool {
        if let Some(now) = self.now.as_mut() {
            now.discard_play();
        }
        self.failures.fail()
    }

    /// The held track played to its end: the run of failures is over and its stored error
    /// is cleared.
    pub(super) fn played_through(&mut self, effects: &mut PlayerEffects) {
        self.failures.reset();
        if let Some(id) = self.now.as_mut().and_then(NowPlaying::take_stale_error) {
            effects.mark_error(id, None);
        }
    }

    /// The owner chose what to play: a new run, whatever failed before.
    pub(super) fn reset_failures(&mut self) {
        self.failures.reset();
    }

    pub(super) fn engine_acknowledged_load(&mut self) {
        self.engine.acknowledge();
    }

    /// True when an engine event is about the track the player holds.
    pub(super) fn hears_engine(&self) -> bool {
        self.engine.is_current()
    }

    /// The engine finished, failed or was stopped and holds nothing.
    pub(super) fn engine_stopped(&mut self) {
        self.engine.unload();
    }

    /// The track to queue next; when missing tracks were dropped on the way, the queue the UI
    /// shows changed too.
    fn peek_dropping_missing(
        &mut self,
        effects: &mut PlayerEffects,
    ) -> Result<Option<LocatedTrack>, AppError> {
        let queued_before = self.queued_count();
        let next = self.navigator.peek(&mut self.queue)?;
        if self.queued_count() != queued_before {
            effects.queue_changed();
        }
        Ok(next)
    }

    fn queued_count(&self) -> usize {
        self.queue.context().track_ids.len() + self.queue.up_next_len()
    }

    /// Passes `found` through; when nothing playable was found, the queue's current track goes
    /// back to the library track still held, which a search through missing tracks moved off.
    fn unless_none_found(&mut self, found: Option<LocatedTrack>) -> Option<LocatedTrack> {
        if found.is_none() {
            if let Some(id) = self.current_track().and_then(|track| track.id) {
                self.queue.return_to(id);
            }
        }
        found
    }

    /// Holds `track` at `start_ms` without telling the engine; the next play loads it there.
    pub(super) fn hold(&mut self, track: LocatedTrack, start_ms: u64, effects: &mut PlayerEffects) {
        self.now = Some(NowPlaying::new(track, start_ms));
        self.position_ms = start_ms;
        effects.queue_changed();
    }

    fn send_volume(&self, effects: &mut PlayerEffects) {
        effects.command(EngineCommand::SetVolume(self.volume.audible_level()));
        effects.state_changed();
    }

    fn context_label(&self) -> Option<String> {
        let label = &self.queue.context().label;
        let shows_context = self.current_track().is_some_and(|track| track.id.is_some());
        (shows_context && !label.is_empty()).then(|| label.clone())
    }
}
