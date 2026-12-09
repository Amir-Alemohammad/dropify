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

    pub fn into_ids(self) -> Vec<TrackId> {
        self.ids
    }
}
