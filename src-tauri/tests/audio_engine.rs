mod common;

use std::path::PathBuf;
use std::time::Duration;

use common::fixture;
use crossbeam_channel::{Receiver, Sender};
use dropify_lib::constants::timing::POSITION_EVENT_INTERVAL;
use dropify_lib::player::{AudioEngine, NullAudioOutput, NullDevice, VolumeCurve};
use dropify_lib::types::{EngineCommand, EngineEvent};

/// Safety net only: every wait below is for an event the fake clock has already caused.
const EVENT_TIMEOUT: Duration = Duration::from_secs(10);
/// Upper bound on fake-clock ticks for one track run (about 50 s of fake audio).
const MAX_TICKS: usize = 200;
const MAX_GAP: Duration = Duration::from_millis(50);
const INTERVAL_MS: u64 = POSITION_EVENT_INTERVAL.as_millis() as u64;

/// An engine on its own thread, driven by a fake clock that renders audio into nothing.
struct Harness {
    commands: Sender<EngineCommand>,
    events: Receiver<EngineEvent>,
    device: NullDevice,
}

impl Harness {
    fn new() -> Self {
        let (output, device) = NullAudioOutput::new();
        let (commands, events) = AudioEngine::spawn(Box::new(output));
        Self {
            commands,
            events,
            device,
        }
    }

    fn send(&self, command: EngineCommand) {
        self.commands.send(command).expect("engine is running");
    }

    fn load_and_play(&self, name: &str) {
        self.send(EngineCommand::Load {
            path: fixture(name),
            start_ms: 0,
        });
        self.send(EngineCommand::Play);
    }

    fn next_event(&self) -> EngineEvent {
        self.events
            .recv_timeout(EVENT_TIMEOUT)
            .expect("an engine event")
    }

    fn next_position(&self) -> u64 {
        match self.next_event() {
            EngineEvent::Position(ms) => ms,
            other => panic!("expected a position, got {other:?}"),
        }
    }

    /// One tick of the fake clock, then the position it reports.
    fn tick_position(&self) -> u64 {
        self.device.tick();
        self.next_position()
    }

    /// Ticks the fake clock until an event matches `done`; returns every event seen.
    fn run_until(&self, done: impl Fn(&EngineEvent) -> bool) -> Vec<EngineEvent> {
        let mut seen = Vec::new();
        for _ in 0..MAX_TICKS {
            self.device.tick();
            seen.extend(self.events.try_iter());
            if seen.iter().any(&done) {
                return seen;
            }
        }
        panic!("no matching event after {MAX_TICKS} ticks: {seen:?}");
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = self.commands.send(EngineCommand::Shutdown);
    }
}

fn positions(events: &[EngineEvent]) -> Vec<u64> {
    events
        .iter()
        .filter_map(|event| match event {
            EngineEvent::Position(ms) => Some(*ms),
            _ => None,
        })
        .collect()
}

fn is_finished(event: &EngineEvent) -> bool {
    matches!(event, EngineEvent::Finished)
}

#[test]
fn playing_reports_positions_then_finishes() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    let events = engine.run_until(is_finished);
    let positions = positions(&events);
    assert_eq!(positions.first(), Some(&INTERVAL_MS), "{events:?}");
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{positions:?}"
    );
    assert!(positions.len() >= 11, "{positions:?}");
    assert!(*positions.last().unwrap() <= 3_000, "{positions:?}");
    assert!(is_finished(events.last().unwrap()), "{events:?}");
}

#[test]
fn pause_stops_ticks_and_time() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    let before = engine.tick_position();
    engine.send(EngineCommand::Pause);
    for _ in 0..4 {
        engine.device.tick();
    }
    engine.send(EngineCommand::Play);
    let after = engine.tick_position();
    assert_eq!(after, before + INTERVAL_MS);
}

#[test]
fn seek_moves_the_next_position_past_the_target() {
    let engine = Harness::new();
    engine.load_and_play("tone-vbr-noxing.mp3");
    engine.tick_position();
    engine.send(EngineCommand::Seek(2_000));
    let landed = engine.next_position();
    assert!(landed >= 2_000, "landed at {landed}");
    let next = engine.tick_position();
    assert!(next >= 2_000 + INTERVAL_MS / 2, "next position {next}");
}

#[test]
fn load_can_start_part_way_in() {
    let engine = Harness::new();
    engine.send(EngineCommand::Load {
        path: fixture("tone.flac"),
        start_ms: 1_000,
    });
    engine.send(EngineCommand::Play);
    let position = engine.tick_position();
    assert!(position >= 1_000 + INTERVAL_MS / 2, "position {position}");
}

#[test]
fn preloaded_next_track_follows_without_a_gap() {
    let engine = Harness::new();
    engine.load_and_play("tone.flac");
    engine.send(EngineCommand::Preload(Some(fixture("tone.wav"))));
    let events = engine.run_until(is_finished);
    let started = events
        .iter()
        .position(|event| matches!(event, EngineEvent::NextStarted))
        .unwrap_or_else(|| panic!("next track never started: {events:?}"));
    let after_start = positions(&events[started..]);
    assert!(after_start[0] < 1_000, "{after_start:?}");
    assert!(
        after_start.len() >= 11,
        "second track played: {after_start:?}"
    );
    let gap = engine.device.longest_gap();
    assert!(gap < MAX_GAP, "gap between tracks {gap:?}");
}

/// Control for the gap measure: a track loaded only after the previous one finished starts
/// at least one tick late.
#[test]
fn a_track_loaded_after_the_end_starts_after_a_gap() {
    let engine = Harness::new();
    engine.load_and_play("tone.flac");
    engine.run_until(is_finished);
    engine.load_and_play("tone.wav");
    engine.run_until(is_finished);
    let gap = engine.device.longest_gap();
    assert!(gap >= MAX_GAP, "gap between tracks {gap:?}");
}

#[test]
fn volume_follows_the_curve_and_survives_a_new_device() {
    let engine = Harness::new();
    engine.send(EngineCommand::SetVolume(50.0));
    engine.load_and_play("tone.flac");
    engine.tick_position();
    let expected = VolumeCurve::amplitude(50.0);
    assert_eq!(engine.device.amplitude(), expected);
    engine.device.fail();
    engine.device.tick();
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.send(EngineCommand::Play);
    engine.tick_position();
    assert_eq!(engine.device.amplitude(), expected);
}

#[test]
fn a_truncated_file_reports_an_error() {
    let engine = Harness::new();
    engine.load_and_play("truncated.mp3");
    let events = engine.run_until(|event| matches!(event, EngineEvent::Error(_)));
    assert!(!events.iter().any(is_finished), "{events:?}");
}

#[test]
fn a_file_that_cannot_open_reports_an_error_on_load() {
    let engine = Harness::new();
    engine.send(EngineCommand::Load {
        path: PathBuf::from("/nonexistent/dropify/absent.mp3"),
        start_ms: 0,
    });
    assert!(matches!(engine.next_event(), EngineEvent::Error(_)));
}

#[test]
fn device_loss_pauses_and_play_reopens_the_device() {
    let engine = Harness::new();
    engine.load_and_play("tone.flac");
    let before = engine.tick_position();
    engine.device.fail();
    engine.device.tick();
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.device.tick();
    engine.send(EngineCommand::Play);
    let after = engine.tick_position();
    assert!(after > before, "resumed at {after}, was at {before}");
    assert_eq!(engine.device.opens(), 2);
}

#[test]
fn stop_ends_playback_quietly() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    engine.tick_position();
    engine.send(EngineCommand::Stop);
    engine.send(EngineCommand::Play);
    engine.device.tick();
    engine.send(EngineCommand::Load {
        path: PathBuf::from("/nonexistent/dropify/marker.mp3"),
        start_ms: 0,
    });
    assert!(matches!(engine.next_event(), EngineEvent::Error(_)));
}
