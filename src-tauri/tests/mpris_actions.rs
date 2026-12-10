use std::sync::{Arc, Mutex};

use dropify_lib::desktop::{MprisActions, MprisMetadataMapper, MprisPlayer};
use dropify_lib::errors::AppError;
use dropify_lib::types::{PlayerState, RepeatMode, TrackId};
use mpris_server::{LoopStatus, Time, TrackId as MprisTrackId};

/// A player that records what it is told and changes its state the way the real one does.
struct FakePlayer {
    state: Mutex<PlayerState>,
    calls: Mutex<Vec<String>>,
}

impl FakePlayer {
    fn new(state: PlayerState) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(state),
            calls: Mutex::new(Vec::new()),
        })
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn record(&self, call: String) -> Result<PlayerState, AppError> {
        self.calls.lock().unwrap().push(call);
        Ok(self.state.lock().unwrap().clone())
    }

    fn change(
        &self,
        call: String,
        edit: impl FnOnce(&mut PlayerState),
    ) -> Result<PlayerState, AppError> {
        edit(&mut self.state.lock().unwrap());
        self.record(call)
    }
}

impl MprisPlayer for FakePlayer {
    fn state(&self) -> Result<PlayerState, AppError> {
        Ok(self.state.lock().unwrap().clone())
    }
    fn toggle_play(&self) -> Result<PlayerState, AppError> {
        self.record("toggle_play".into())
    }
    fn play(&self) -> Result<PlayerState, AppError> {
        self.record("play".into())
    }
    fn pause(&self) -> Result<PlayerState, AppError> {
        self.record("pause".into())
    }
    fn next(&self) -> Result<PlayerState, AppError> {
        self.record("next".into())
    }
    fn previous(&self) -> Result<PlayerState, AppError> {
        self.record("previous".into())
    }
    fn seek(&self, position_ms: u64) -> Result<PlayerState, AppError> {
        self.record(format!("seek {position_ms}"))
    }
    fn set_volume(&self, volume: u8) -> Result<PlayerState, AppError> {
        self.record(format!("volume {volume}"))
    }
    fn set_shuffle(&self, shuffle: bool) -> Result<PlayerState, AppError> {
        self.record(format!("shuffle {shuffle}"))
    }
    fn set_repeat(&self, repeat: RepeatMode) -> Result<PlayerState, AppError> {
        self.change(format!("repeat {repeat:?}"), |state| state.repeat = repeat)
    }
}

fn loaded_state() -> PlayerState {
    PlayerState {
        current: Some(TrackId(7)),
        playing: true,
        position_ms: 10_000,
        duration_ms: 60_000,
        volume: 80,
        muted: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        context_label: None,
    }
}

fn empty_state() -> PlayerState {
    PlayerState {
        current: None,
        position_ms: 0,
        duration_ms: 0,
        playing: false,
        ..loaded_state()
    }
}

fn actions(state: PlayerState) -> (Arc<FakePlayer>, MprisActions) {
    let player = FakePlayer::new(state);
    let actions = MprisActions::new(player.clone());
    (player, actions)
}

#[test]
fn transport_calls_map_to_the_player() {
    let (player, actions) = actions(loaded_state());
    actions.play_pause().unwrap();
    actions.play().unwrap();
    actions.pause().unwrap();
    actions.next().unwrap();
    actions.previous().unwrap();
    assert_eq!(
        player.calls(),
        ["toggle_play", "play", "pause", "next", "previous"]
    );
}

#[test]
fn stop_pauses() {
    let (player, actions) = actions(loaded_state());
    actions.stop().unwrap();
    assert_eq!(player.calls(), ["pause"]);
}

#[test]
fn seek_moves_by_the_offset_from_the_current_position() {
    let (player, actions) = actions(loaded_state());
    actions.seek_by(Time::from_millis(5_000)).unwrap();
    actions.seek_by(Time::from_millis(-4_000)).unwrap();
    assert_eq!(player.calls(), ["seek 15000", "seek 6000"]);
}

#[test]
fn seek_before_the_start_goes_to_the_start() {
    let (player, actions) = actions(loaded_state());
    actions.seek_by(Time::from_millis(-30_000)).unwrap();
    assert_eq!(player.calls(), ["seek 0"]);
}

#[test]
fn seek_past_the_end_goes_to_the_next_track() {
    let (player, actions) = actions(loaded_state());
    actions.seek_by(Time::from_millis(55_000)).unwrap();
    assert_eq!(player.calls(), ["next"]);
}

#[test]
fn seek_with_nothing_loaded_does_nothing() {
    let (player, actions) = actions(empty_state());
    actions.seek_by(Time::from_millis(5_000)).unwrap();
    assert!(player.calls().is_empty());
}

#[test]
fn set_position_seeks_on_the_current_track() {
    let (player, actions) = actions(loaded_state());
    let current = MprisMetadataMapper::track_id(TrackId(7));
    actions
        .set_position(&current, Time::from_millis(42_000))
        .unwrap();
    assert_eq!(player.calls(), ["seek 42000"]);
}

#[test]
fn set_position_with_a_stale_track_id_is_ignored() {
    let (player, actions) = actions(loaded_state());
    let stale = MprisMetadataMapper::track_id(TrackId(6));
    actions
        .set_position(&stale, Time::from_millis(42_000))
        .unwrap();
    actions
        .set_position(&MprisTrackId::NO_TRACK, Time::from_millis(1_000))
        .unwrap();
    assert!(player.calls().is_empty());
}

#[test]
fn set_position_outside_the_track_is_ignored() {
    let (player, actions) = actions(loaded_state());
    let current = MprisMetadataMapper::track_id(TrackId(7));
    actions
        .set_position(&current, Time::from_millis(-1))
        .unwrap();
    actions
        .set_position(&current, Time::from_millis(60_001))
        .unwrap();
    assert!(player.calls().is_empty());
}

#[test]
fn volume_is_set_as_a_level() {
    let (player, actions) = actions(loaded_state());
    actions.set_volume(0.25).unwrap();
    actions.set_volume(3.0).unwrap();
    assert_eq!(player.calls(), ["volume 25", "volume 100"]);
}

#[test]
fn shuffle_is_set() {
    let (player, actions) = actions(loaded_state());
    actions.set_shuffle(true).unwrap();
    assert_eq!(player.calls(), ["shuffle true"]);
}

#[test]
fn loop_status_sets_the_repeat_mode_in_one_change() {
    let (player, actions) = actions(loaded_state());
    actions.set_loop_status(LoopStatus::Track).unwrap();
    assert_eq!(player.state().unwrap().repeat, RepeatMode::One);
    assert_eq!(player.calls(), ["repeat One"]);
}

#[test]
fn loop_status_already_set_changes_nothing() {
    let (player, actions) = actions(loaded_state());
    actions.set_loop_status(LoopStatus::None).unwrap();
    assert!(player.calls().is_empty());
}

fn unknown_length_state() -> PlayerState {
    PlayerState {
        duration_ms: 0,
        ..loaded_state()
    }
}

#[test]
fn seek_on_a_track_of_unknown_length_is_not_bounded() {
    let (player, actions) = actions(unknown_length_state());
    actions.seek_by(Time::from_millis(5_000)).unwrap();
    assert_eq!(player.calls(), ["seek 15000"]);
}

#[test]
fn set_position_on_a_track_of_unknown_length_is_not_bounded() {
    let (player, actions) = actions(unknown_length_state());
    let current = MprisMetadataMapper::track_id(TrackId(7));
    actions
        .set_position(&current, Time::from_millis(42_000))
        .unwrap();
    assert_eq!(player.calls(), ["seek 42000"]);
}
