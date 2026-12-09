use rand::Rng;

use super::shuffle_order::ShuffleOrder;
use crate::types::TrackId;

/// The order the context plays in (original or shuffled) and where playback is within it.
///
/// `cursor` is the index of the last context track reached, or `None` before the first one.
#[derive(Debug, Clone, Default)]
pub struct ContextOrder {
    order: Vec<TrackId>,
    cursor: Option<usize>,
}

impl ContextOrder {
    /// The context in its original order, positioned on `start` when it is in the list.
    pub fn original(ids: &[TrackId], start: Option<TrackId>) -> Self {
        Self {
            order: ids.to_vec(),
            cursor: Self::position_of(ids, start),
        }
    }

    /// An order saved earlier, with its cursor; `None` unless it holds exactly the tracks of
    /// `ids` and the cursor lies inside it.
    pub fn saved(ids: &[TrackId], order: Vec<TrackId>, cursor: Option<usize>) -> Option<Self> {
        let mut expected = ids.to_vec();
        let mut found = order.clone();
        expected.sort_unstable();
        found.sort_unstable();
        let cursor_fits = cursor.is_none_or(|index| index < order.len());
        (expected == found && cursor_fits).then_some(Self { order, cursor })
    }

    /// Every track of the context in play order.
    pub fn ids(&self) -> &[TrackId] {
        &self.order
    }

    /// The index of the last track reached.
    pub fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    /// A shuffled context with `start` first when it is in the list.
    pub fn shuffled<R: Rng + ?Sized>(ids: &[TrackId], start: Option<TrackId>, rng: &mut R) -> Self {
        let order = ShuffleOrder::new(ids, start, rng).into_ids();
        let cursor = Self::position_of(&order, start).map(|_| 0);
        Self { order, cursor }
    }

    /// A shuffled context for a new pass, positioned before its first track and not starting
    /// with `just_played` when it holds other tracks.
    pub fn shuffled_pass<R: Rng + ?Sized>(
        ids: &[TrackId],
        just_played: Option<TrackId>,
        rng: &mut R,
    ) -> Self {
        Self {
            order: ShuffleOrder::new_pass(ids, just_played, rng).into_ids(),
            cursor: None,
        }
    }

    /// The last context track reached.
    pub fn anchor(&self) -> Option<TrackId> {
        self.cursor.map(|index| self.order[index])
    }

    /// The tracks still to come in the context.
    pub fn upcoming(&self) -> &[TrackId] {
        &self.order[self.next_index()..]
    }

    /// Moves to the next track; `None` (and no move) at the end.
    pub fn advance(&mut self) -> Option<TrackId> {
        let index = self.next_index();
        let id = *self.order.get(index)?;
        self.cursor = Some(index);
        Some(id)
    }

    /// Moves to the track before the cursor; `None` (and no move) at the start.
    pub fn step_back(&mut self) -> Option<TrackId> {
        let index = self.cursor?.checked_sub(1)?;
        self.cursor = Some(index);
        Some(self.order[index])
    }

    /// Moves to the `offset`-th upcoming track.
    pub fn jump_upcoming(&mut self, offset: usize) -> Option<TrackId> {
        let index = self.next_index() + offset;
        let id = *self.order.get(index)?;
        self.cursor = Some(index);
        Some(id)
    }

    /// Shuffles the upcoming tracks only; those already played keep their place.
    pub fn reshuffle_upcoming<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        let start = self.next_index();
        let shuffled = ShuffleOrder::new(&self.order[start..], None, rng).into_ids();
        self.order.splice(start.., shuffled);
    }

    /// Back to the original order, continuing from the track reached.
    pub fn restore_original(&mut self, ids: &[TrackId]) {
        self.cursor = Self::position_of(ids, self.anchor());
        self.order = ids.to_vec();
    }

    /// Drops tracks that fail `keep`; the cursor stays on the last kept track at or before it.
    pub fn retain(&mut self, keep: impl Fn(&TrackId) -> bool) {
        let kept_through_cursor = self
            .cursor
            .map(|index| self.order[..=index].iter().filter(|id| keep(id)).count());
        self.order.retain(keep);
        self.cursor = kept_through_cursor.and_then(|kept| kept.checked_sub(1));
    }

    fn next_index(&self) -> usize {
        self.cursor.map_or(0, |index| index + 1)
    }

    fn position_of(ids: &[TrackId], id: Option<TrackId>) -> Option<usize> {
        let id = id?;
        ids.iter().position(|candidate| *candidate == id)
    }
}
