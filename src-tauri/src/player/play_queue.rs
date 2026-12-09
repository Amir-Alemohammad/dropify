use std::collections::HashSet;
use std::time::Duration;

use rand::Rng;

use super::context_order::ContextOrder;
use super::up_next_list::UpNextList;
use crate::constants::timing::PREVIOUS_RESTART_THRESHOLD;
use crate::types::{PlayContext, PreviousAction, QueueSnapshot, RepeatMode, SavedSession, TrackId};

/// What plays now and next: the current track, the up-next list, then the rest of a frozen
/// context. Pure logic: no I/O and no clock; the random source is injected.
pub struct PlayQueue {
    context: PlayContext,
    order: ContextOrder,
    up_next: UpNextList,
    current: Option<TrackId>,
    /// False while the current track came from the up-next list rather than the context.
    on_context_track: bool,
    shuffle: bool,
    repeat: RepeatMode,
    rng: Box<dyn Rng + Send>,
}

impl PlayQueue {
    pub fn new(rng: Box<dyn Rng + Send>) -> Self {
        Self {
            context: PlayContext::empty(),
            order: ContextOrder::default(),
            up_next: UpNextList::default(),
            current: None,
            on_context_track: false,
            shuffle: false,
            repeat: RepeatMode::Off,
            rng,
        }
    }

    pub fn current(&self) -> Option<TrackId> {
        self.current
    }

    pub fn context(&self) -> &PlayContext {
        &self.context
    }

    /// How many tracks the owner queued by hand.
    pub fn up_next_len(&self) -> usize {
        self.up_next.len()
    }

    pub fn up_next(&self) -> &[TrackId] {
        self.up_next.as_slice()
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    /// Plays `start_id` from a new context. The up-next list is kept.
    pub fn start(&mut self, context: PlayContext, start_id: TrackId) {
        self.context = context;
        self.order = self.build_order(Some(start_id));
        self.current = Some(start_id);
        self.on_context_track = self.order.anchor() == Some(start_id);
    }

    /// Sets the queue back to a saved session: the saved current track in its context, in the
    /// saved play order when it still fits the context, then the saved up-next list.
    pub fn restore(&mut self, saved: SavedSession) {
        let Some(current) = saved.current_track_id else {
            return;
        };
        self.shuffle = saved.shuffle;
        self.repeat = saved.repeat;
        self.start(saved.context, current);
        if let Some(order) =
            ContextOrder::saved(&self.context.track_ids, saved.order, saved.order_cursor)
        {
            self.order = order;
            self.on_context_track = self.order.anchor() == Some(current);
        }
        self.up_next.clear();
        self.up_next.push_back(&saved.up_next);
    }

    /// Forgets the current track, the context and the up-next list; shuffle and repeat stay.
    pub fn clear(&mut self) {
        self.context = PlayContext::empty();
        self.order = ContextOrder::default();
        self.up_next.clear();
        self.current = None;
        self.on_context_track = false;
    }

    /// The play order of the context and the index of the last track reached in it.
    pub fn play_order(&self) -> (&[TrackId], Option<usize>) {
        (self.order.ids(), self.order.cursor())
    }

    /// The next track, or `None` when playback should stop. `auto` is true when the previous
    /// track ended by itself; Repeat One only replays then (FR-005-6).
    pub fn next(&mut self, auto: bool) -> Option<TrackId> {
        if let Some(current) = self.current {
            if auto && self.repeat == RepeatMode::One {
                return Some(current);
            }
        }
        if let Some(id) = self.up_next.pop_front() {
            return Some(self.play_off_context(id));
        }
        self.current?;
        let id = self.advance_context()?;
        Some(self.play_on_context(id))
    }

    /// The track `next(true)` would give, without moving: what the engine queues for a
    /// gapless hand-over. `None` at the end, and at the end of a shuffled pass with Repeat All,
    /// whose new order is only drawn when it is reached.
    pub fn peek_next(&self) -> Option<TrackId> {
        let current = self.current?;
        if self.repeat == RepeatMode::One {
            return Some(current);
        }
        self.up_next
            .as_slice()
            .first()
            .or_else(|| self.order.upcoming().first())
            .or_else(|| self.first_of_new_pass())
            .copied()
    }

    /// Makes `id` the current track again, after a search for the next one moved through
    /// missing tracks and found nothing playable: the queue then names the track still held.
    pub fn return_to(&mut self, id: TrackId) {
        self.current = Some(id);
        self.on_context_track = self.order.anchor() == Some(id);
    }

    /// Restart the current track after more than 3 s of play, otherwise go back (FR-005-7).
    pub fn previous(&mut self, position_ms: u64) -> PreviousAction {
        if Duration::from_millis(position_ms) > PREVIOUS_RESTART_THRESHOLD {
            return PreviousAction::Restart;
        }
        match self.step_back_in_context() {
            Some(id) => PreviousAction::Go(self.play_on_context(id)),
            None => PreviousAction::Restart,
        }
    }

    /// Puts `ids` in front of the up-next list.
    pub fn play_next(&mut self, ids: &[TrackId]) {
        self.up_next.push_front(ids);
    }

    /// Puts `ids` at the end of the up-next list.
    pub fn enqueue(&mut self, ids: &[TrackId]) {
        self.up_next.push_back(ids);
    }

    pub fn remove_up_next(&mut self, index: usize) -> Option<TrackId> {
        self.up_next.remove(index)
    }

    pub fn move_up_next(&mut self, from: usize, to: usize) -> bool {
        self.up_next.move_item(from, to)
    }

    pub fn clear_up_next(&mut self) {
        self.up_next.clear();
    }

    /// Plays the entry at `index` of the list the UI shows (up next, then the rest of the
    /// context). Up-next entries before it are dropped; the context continues after it.
    pub fn jump_to(&mut self, index: usize) -> Option<TrackId> {
        let up_next_len = self.up_next.len();
        if index < up_next_len {
            let id = self.up_next.take_through(index)?;
            return Some(self.play_off_context(id));
        }
        let id = self.order.jump_upcoming(index - up_next_len)?;
        Some(self.play_on_context(id))
    }

    /// Turning shuffle on shuffles what is left; turning it off continues in the original
    /// order from the current track (FR-005-5).
    pub fn set_shuffle(&mut self, shuffle: bool) {
        if shuffle == self.shuffle {
            return;
        }
        self.shuffle = shuffle;
        if shuffle {
            self.order.reshuffle_upcoming(&mut *self.rng);
        } else {
            self.order.restore_original(&self.context.track_ids);
        }
    }

    pub fn set_repeat(&mut self, repeat: RepeatMode) {
        self.repeat = repeat;
    }

    /// Drops tracks whose files are gone from up next and the context (FR-005-13). The current
    /// track is left alone so it can play out.
    pub fn skip_missing(&mut self, missing: &HashSet<TrackId>) {
        let keep = |id: &TrackId| !missing.contains(id);
        self.up_next.retain(keep);
        self.order.retain(keep);
        self.context.track_ids.retain(keep);
    }

    /// The queue as the UI shows it, listing at most `limit` tracks of the rest of the context.
    pub fn snapshot(&self, limit: usize) -> QueueSnapshot {
        let upcoming = self.order.upcoming();
        QueueSnapshot {
            current: self.current,
            up_next: self.up_next.as_slice().to_vec(),
            then: upcoming.iter().take(limit).copied().collect(),
            then_total: upcoming.len() as u32,
        }
    }

    fn build_order(&mut self, start: Option<TrackId>) -> ContextOrder {
        let ids = &self.context.track_ids;
        if self.shuffle {
            ContextOrder::shuffled(ids, start, &mut *self.rng)
        } else {
            ContextOrder::original(ids, start)
        }
    }

    /// The order of a Repeat All pass after the last one ran out; a shuffled pass does not
    /// start with the track that just ended.
    fn new_pass(&mut self) -> ContextOrder {
        if !self.shuffle {
            return self.build_order(None);
        }
        ContextOrder::shuffled_pass(&self.context.track_ids, self.current, &mut *self.rng)
    }

    /// Next context track; with Repeat All the context starts again when it runs out.
    fn advance_context(&mut self) -> Option<TrackId> {
        if let Some(id) = self.order.advance() {
            return Some(id);
        }
        if self.repeat != RepeatMode::All {
            return None;
        }
        self.order = self.new_pass();
        self.order.advance()
    }

    /// Where Repeat All starts again in the original order.
    fn first_of_new_pass(&self) -> Option<&TrackId> {
        let restarts = self.repeat == RepeatMode::All && !self.shuffle;
        restarts.then(|| self.context.track_ids.first()).flatten()
    }

    /// The context track before the current one; from an up-next track, the context track
    /// that was reached last.
    fn step_back_in_context(&mut self) -> Option<TrackId> {
        if self.on_context_track {
            self.order.step_back()
        } else {
            self.order.anchor()
        }
    }

    fn play_on_context(&mut self, id: TrackId) -> TrackId {
        self.current = Some(id);
        self.on_context_track = true;
        id
    }

    fn play_off_context(&mut self, id: TrackId) -> TrackId {
        self.current = Some(id);
        self.on_context_track = false;
        id
    }
}
