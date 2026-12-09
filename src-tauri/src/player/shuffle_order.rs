use rand::seq::SliceRandom;
use rand::Rng;

use crate::types::TrackId;

/// A random order of tracks in which every track appears once (FR-005-5).
///
/// The random source is injected so tests can use a seeded one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShuffleOrder {
    ids: Vec<TrackId>,
}

impl ShuffleOrder {
    /// Shuffles `ids`. When `current` is one of them it comes first and the rest follow shuffled.
    pub fn new<R: Rng + ?Sized>(ids: &[TrackId], current: Option<TrackId>, rng: &mut R) -> Self {
        let mut rest = ids.to_vec();
        let first = current
            .and_then(|id| rest.iter().position(|candidate| *candidate == id))
            .map(|position| rest.remove(position));
        rest.shuffle(rng);
        Self {
            ids: first.into_iter().chain(rest).collect(),
        }
    }

    /// Shuffles `ids` for a new pass. `just_played` never comes first unless it is the only track.
    pub fn new_pass<R: Rng + ?Sized>(
        ids: &[TrackId],
        just_played: Option<TrackId>,
        rng: &mut R,
    ) -> Self {
        let mut order = Self::new(ids, None, rng);
        if order.ids.len() > 1 && order.ids.first().copied() == just_played {
            order.ids.swap(0, 1);
        }
        order
    }

    pub fn into_ids(self) -> Vec<TrackId> {
        self.ids
    }
}
