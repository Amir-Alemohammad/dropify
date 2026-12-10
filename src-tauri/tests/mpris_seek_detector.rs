use dropify_lib::desktop::SeekDetector;
use dropify_lib::types::{PlayerState, RepeatMode, TrackId};

fn state(current: i64, position_ms: u64) -> PlayerState {
    PlayerState {
        current: Some(TrackId(current)),
        playing: true,
        position_ms,
        duration_ms: 60_000,
        volume: 50,
        muted: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        context_label: None,
    }
}

#[test]
fn the_first_state_is_not_a_seek() {
    let mut detector = SeekDetector::new();
    assert_eq!(detector.state(&state(1, 30_000)), None);
}

#[test]
fn a_jump_on_the_same_track_is_a_seek() {
    let mut detector = SeekDetector::new();
    detector.state(&state(1, 10_000));
    assert_eq!(detector.state(&state(1, 40_000)), Some(40_000));
    assert_eq!(detector.state(&state(1, 2_000)), Some(2_000));
}

#[test]
fn positions_heard_while_playing_are_followed() {
    let mut detector = SeekDetector::new();
    detector.state(&state(1, 10_000));
    for position in [10_250, 10_500, 10_750, 11_000, 11_250, 11_500] {
        detector.position(position);
    }
    assert_eq!(detector.state(&state(1, 11_600)), None);
}

#[test]
fn a_small_difference_is_not_a_seek() {
    let mut detector = SeekDetector::new();
    detector.state(&state(1, 10_000));
    assert_eq!(detector.state(&state(1, 10_900)), None);
}

#[test]
fn a_new_track_is_not_a_seek() {
    let mut detector = SeekDetector::new();
    detector.state(&state(1, 50_000));
    assert_eq!(detector.state(&state(2, 0)), None);
}
