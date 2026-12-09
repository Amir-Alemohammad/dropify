use std::collections::HashSet;

use dropify_lib::player::{PlayQueue, ShuffleOrder};
use dropify_lib::types::{ContextKind, PlayContext, PreviousAction, RepeatMode, TrackId};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn id(n: i64) -> TrackId {
    TrackId(n)
}

fn ids(range: std::ops::RangeInclusive<i64>) -> Vec<TrackId> {
    range.map(TrackId).collect()
}

fn context(count: i64) -> PlayContext {
    PlayContext {
        kind: ContextKind::All,
        label: "All tracks".to_string(),
        track_ids: ids(1..=count),
    }
}

fn queue() -> PlayQueue {
    PlayQueue::new(Box::new(StdRng::seed_from_u64(7)))
}

/// Starts a queue on track `start` of a context of `count` tracks.
fn started(count: i64, start: i64) -> PlayQueue {
    let mut queue = queue();
    queue.start(context(count), id(start));
    queue
}

/// Calls `next(true)` until the queue stops, returning every track it gave.
fn drain(queue: &mut PlayQueue) -> Vec<TrackId> {
    std::iter::from_fn(|| queue.next(true)).collect()
}

#[test]
fn next_after_starting_at_index_four_gives_index_five() {
    let mut queue = started(10, 5); // index 4 is track 5
    assert_eq!(queue.current(), Some(id(5)));
    assert_eq!(queue.next(false), Some(id(6))); // index 5
    assert_eq!(queue.current(), Some(id(6)));
}

#[test]
fn up_next_plays_before_the_rest_of_the_context() {
    let mut queue = started(10, 1);
    queue.play_next(&[id(100)]);
    queue.enqueue(&[id(200), id(300)]);
    let played: Vec<_> = (0..5).filter_map(|_| queue.next(false)).collect();
    assert_eq!(played, vec![id(100), id(200), id(300), id(2), id(3)]);
}

#[test]
fn play_next_puts_the_latest_track_first_and_keeps_batch_order() {
    let mut queue = started(5, 1);
    queue.play_next(&[id(100), id(101)]);
    queue.play_next(&[id(102)]);
    queue.enqueue(&[id(200)]);
    assert_eq!(
        queue.snapshot(0).up_next,
        vec![id(102), id(100), id(101), id(200)]
    );
}

#[test]
fn shuffle_plays_every_track_once_then_stops_with_repeat_off() {
    let mut queue = queue();
    queue.set_shuffle(true);
    queue.start(context(4), id(2));
    let mut played = vec![queue.current().unwrap()];
    played.extend(drain(&mut queue));
    assert_eq!(played[0], id(2));
    assert_eq!(played.len(), 4);
    assert_eq!(played.iter().collect::<HashSet<_>>().len(), 4);
    assert_eq!(queue.next(true), None);
}

#[test]
fn turning_shuffle_on_keeps_played_tracks_and_shuffles_the_rest() {
    let mut queue = started(20, 1);
    queue.next(false);
    queue.set_shuffle(true);
    let rest = drain(&mut queue);
    assert_eq!(rest.len(), 18);
    assert_ne!(rest, ids(3..=20));
    assert_eq!(
        rest.iter().copied().collect::<HashSet<_>>(),
        ids(3..=20).into_iter().collect()
    );
}

#[test]
fn turning_shuffle_off_continues_in_original_order_from_current() {
    let mut queue = queue();
    queue.set_shuffle(true);
    queue.start(context(10), id(1));
    let current = queue.next(false).unwrap();
    queue.set_shuffle(false);
    let rest = drain(&mut queue);
    assert_eq!(rest, ids(current.0 + 1..=10));
}

#[test]
fn repeat_one_replays_on_auto_advance_but_next_moves_on() {
    let mut queue = started(3, 2);
    queue.set_repeat(RepeatMode::One);
    assert_eq!(queue.next(true), Some(id(2)));
    assert_eq!(queue.next(true), Some(id(2)));
    assert_eq!(queue.next(false), Some(id(3)));
}

#[test]
fn repeat_all_restarts_the_context_in_order_without_shuffle() {
    let mut queue = started(3, 2);
    queue.set_repeat(RepeatMode::All);
    assert_eq!(queue.next(true), Some(id(3)));
    assert_eq!(queue.next(true), Some(id(1)));
    assert_eq!(queue.next(true), Some(id(2)));
}

#[test]
fn repeat_all_reshuffles_each_pass_with_shuffle_on() {
    let mut queue = queue();
    queue.set_shuffle(true);
    queue.set_repeat(RepeatMode::All);
    queue.start(context(12), id(1));
    (0..11).for_each(|_| {
        queue.next(true);
    });
    let mut passes = Vec::new();
    for _ in 0..3 {
        let pass: Vec<_> = (0..12).filter_map(|_| queue.next(true)).collect();
        assert_eq!(pass.iter().collect::<HashSet<_>>().len(), 12);
        passes.push(pass);
    }
    assert_ne!(passes[0], passes[1]);
    assert_ne!(passes[1], passes[2]);
}

#[test]
fn next_with_nothing_held_starts_the_first_up_next_track() {
    let mut queue = queue();
    queue.enqueue(&[id(10), id(11)]);
    queue.play_next(&[id(9)]);
    assert_eq!(queue.next(false), Some(id(9)));
    assert_eq!(queue.current(), Some(id(9)));
    assert_eq!(queue.next(true), Some(id(10)));
}

#[test]
fn next_with_nothing_held_and_nothing_queued_gives_nothing() {
    assert_eq!(queue().next(false), None);
}

#[test]
fn a_new_shuffled_repeat_all_pass_never_starts_with_the_track_that_just_ended() {
    for seed in 0..200 {
        let mut queue = PlayQueue::new(Box::new(StdRng::seed_from_u64(seed)));
        queue.set_shuffle(true);
        queue.set_repeat(RepeatMode::All);
        queue.start(context(4), id(1));
        let mut last = queue.current().unwrap();
        for _ in 0..24 {
            let played = queue.next(true).unwrap();
            assert_ne!(played, last, "seed {seed}");
            last = played;
        }
    }
}

#[test]
fn a_one_track_repeat_all_context_repeats_that_track() {
    let mut queue = queue();
    queue.set_shuffle(true);
    queue.set_repeat(RepeatMode::All);
    queue.start(context(1), id(1));
    assert_eq!(queue.next(true), Some(id(1)));
}

#[test]
fn repeat_off_stops_after_the_last_track() {
    let mut queue = started(3, 3);
    assert_eq!(queue.next(true), None);
    assert_eq!(queue.current(), Some(id(3)));
}

#[test]
fn previous_after_more_than_three_seconds_restarts() {
    let mut queue = started(5, 3);
    assert_eq!(queue.previous(10_000), PreviousAction::Restart);
    assert_eq!(queue.previous(3_001), PreviousAction::Restart);
    assert_eq!(queue.current(), Some(id(3)));
}

#[test]
fn previous_within_three_seconds_goes_back() {
    let mut queue = started(5, 3);
    assert_eq!(queue.previous(2_000), PreviousAction::Go(id(2)));
    assert_eq!(queue.current(), Some(id(2)));
    assert_eq!(queue.previous(3_000), PreviousAction::Go(id(1)));
}

#[test]
fn previous_on_the_first_track_restarts() {
    let mut queue = started(5, 1);
    assert_eq!(queue.previous(500), PreviousAction::Restart);
}

#[test]
fn previous_from_an_up_next_track_returns_to_the_context_track() {
    let mut queue = started(5, 2);
    queue.play_next(&[id(100)]);
    assert_eq!(queue.next(false), Some(id(100)));
    assert_eq!(queue.previous(500), PreviousAction::Go(id(2)));
    assert_eq!(queue.next(false), Some(id(3)));
}

#[test]
fn context_is_a_frozen_copy_unaffected_by_queue_changes() {
    let mut source = context(5);
    let mut queue = queue();
    queue.start(source.clone(), id(1));
    source.track_ids.push(id(99));
    source.track_ids.remove(0);
    queue.enqueue(&[id(200)]);
    assert_eq!(queue.context().track_ids, ids(1..=5));
    assert_eq!(queue.snapshot(10).then, ids(2..=5));
}

#[test]
fn missing_tracks_are_skipped_in_up_next_and_context() {
    let mut queue = started(6, 1);
    queue.enqueue(&[id(100), id(101)]);
    let missing: HashSet<_> = [id(3), id(100)].into();
    queue.skip_missing(&missing);
    let snapshot = queue.snapshot(10);
    assert_eq!(snapshot.up_next, vec![id(101)]);
    assert_eq!(snapshot.then, vec![id(2), id(4), id(5), id(6)]);
    queue.set_shuffle(true);
    queue.set_shuffle(false);
    assert!(!queue.context().track_ids.contains(&id(3)));
    assert!(!queue.snapshot(10).then.contains(&id(3)));
}

#[test]
fn a_missing_current_track_keeps_its_place_so_next_goes_to_the_following_one() {
    let mut queue = started(5, 2);
    queue.skip_missing(&[id(2)].into());
    assert_eq!(queue.current(), Some(id(2)));
    assert_eq!(queue.next(true), Some(id(3)));
}

#[test]
fn up_next_can_be_reordered_trimmed_and_cleared() {
    let mut queue = started(3, 1);
    queue.enqueue(&[id(10), id(11), id(12), id(13)]);
    assert!(queue.move_up_next(0, 2));
    assert_eq!(
        queue.snapshot(0).up_next,
        ids(11..=12)
            .into_iter()
            .chain([id(10), id(13)])
            .collect::<Vec<_>>()
    );
    assert_eq!(queue.remove_up_next(1), Some(id(12)));
    assert_eq!(queue.remove_up_next(9), None);
    assert!(!queue.move_up_next(0, 9));
    assert_eq!(queue.snapshot(0).up_next, vec![id(11), id(10), id(13)]);
    queue.clear_up_next();
    assert!(queue.snapshot(0).up_next.is_empty());
}

#[test]
fn jump_to_an_up_next_entry_drops_the_ones_before_it() {
    let mut queue = started(5, 1);
    queue.enqueue(&[id(10), id(11), id(12)]);
    assert_eq!(queue.jump_to(1), Some(id(11)));
    assert_eq!(queue.snapshot(0).up_next, vec![id(12)]);
}

#[test]
fn jump_to_a_context_entry_continues_from_there() {
    let mut queue = started(6, 1);
    queue.enqueue(&[id(10)]);
    assert_eq!(queue.jump_to(3), Some(id(4))); // up next has 1, so index 3 is the 3rd context entry
    assert_eq!(queue.snapshot(10).then, ids(5..=6));
    assert_eq!(queue.snapshot(0).up_next, vec![id(10)]);
    assert_eq!(queue.jump_to(99), None);
}

#[test]
fn snapshot_caps_then_and_reports_the_total() {
    let queue = started(10, 1);
    let snapshot = queue.snapshot(3);
    assert_eq!(snapshot.current, Some(id(1)));
    assert_eq!(snapshot.then, ids(2..=4));
    assert_eq!(snapshot.then_total, 9);
}

#[test]
fn an_empty_queue_gives_nothing() {
    let mut queue = queue();
    assert_eq!(queue.next(true), None);
    assert_eq!(queue.previous(0), PreviousAction::Restart);
    assert_eq!(queue.snapshot(5).current, None);
}

#[test]
fn shuffle_order_puts_the_current_track_first_and_keeps_every_track() {
    let mut rng = StdRng::seed_from_u64(1);
    let order = ShuffleOrder::new(&ids(1..=8), Some(id(5)), &mut rng).into_ids();
    assert_eq!(order[0], id(5));
    assert_eq!(order.iter().collect::<HashSet<_>>().len(), 8);
}

#[test]
fn shuffle_order_is_repeatable_for_a_seed_and_differs_between_seeds() {
    let build = |seed| {
        let mut rng = StdRng::seed_from_u64(seed);
        ShuffleOrder::new(&ids(1..=20), None, &mut rng).into_ids()
    };
    assert_eq!(build(3), build(3));
    assert_ne!(build(3), build(4));
}

#[test]
fn peek_next_gives_up_next_then_the_context_without_moving() {
    let mut queue = started(5, 1);
    assert_eq!(queue.peek_next(), Some(id(2)));
    queue.play_next(&[id(9)]);
    assert_eq!(queue.peek_next(), Some(id(9)));
    assert_eq!(queue.current(), Some(id(1)));
    assert_eq!(queue.next(true), Some(id(9)));
    assert_eq!(queue.peek_next(), Some(id(2)));
}

#[test]
fn peek_next_with_repeat_one_gives_the_current_track() {
    let mut queue = started(5, 3);
    queue.set_repeat(RepeatMode::One);
    assert_eq!(queue.peek_next(), Some(id(3)));
}

#[test]
fn peek_next_at_the_end_follows_the_repeat_mode() {
    let mut queue = started(3, 3);
    assert_eq!(queue.peek_next(), None);
    queue.set_repeat(RepeatMode::All);
    assert_eq!(queue.peek_next(), Some(id(1)));
    assert_eq!(queue.next(true), Some(id(1)));
}

#[test]
fn peek_next_does_not_guess_a_new_shuffled_pass() {
    let mut queue = started(3, 1);
    queue.set_shuffle(true);
    queue.set_repeat(RepeatMode::All);
    drain_context(&mut queue);
    assert_eq!(queue.peek_next(), None);
}

/// Moves to the last context track of the current pass.
fn drain_context(queue: &mut PlayQueue) {
    while queue.snapshot(1).then_total > 0 {
        queue.next(false);
    }
}
