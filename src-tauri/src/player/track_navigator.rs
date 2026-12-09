use std::collections::HashSet;

use super::track_locator::TrackLocator;
use super::PlayQueue;
use crate::errors::AppError;
use crate::types::{LocatedTrack, TrackId};

/// Moves through the queue to tracks whose files are there. A track found missing on the way
/// is dropped from the queue and the one after it is tried (FR-005-13).
pub(super) struct TrackNavigator {
    locator: TrackLocator,
}

impl TrackNavigator {
    pub(super) fn new(locator: TrackLocator) -> Self {
        Self { locator }
    }

    /// The next playable track. `auto` is true when the current track ended by itself.
    pub(super) fn next(
        &self,
        queue: &mut PlayQueue,
        auto: bool,
    ) -> Result<Option<LocatedTrack>, AppError> {
        let candidate = queue.next(auto);
        self.settle(queue, candidate)
    }

    /// `candidate`, the track the queue just moved to, if it is playable; otherwise the first
    /// playable track after it.
    pub(super) fn settle(
        &self,
        queue: &mut PlayQueue,
        candidate: Option<TrackId>,
    ) -> Result<Option<LocatedTrack>, AppError> {
        let mut candidate = candidate;
        for _ in 0..Self::most_steps(queue) {
            let Some(id) = candidate else {
                return Ok(None);
            };
            if let Some(track) = self.locator.locate(id)? {
                return Ok(Some(track));
            }
            Self::drop_missing(queue, id);
            candidate = queue.next(false);
        }
        Ok(None)
    }

    /// The playable track to queue behind the current one, without moving the queue.
    pub(super) fn peek(&self, queue: &mut PlayQueue) -> Result<Option<LocatedTrack>, AppError> {
        for _ in 0..Self::most_steps(queue) {
            let Some(id) = queue.peek_next() else {
                return Ok(None);
            };
            if let Some(track) = self.locator.locate(id)? {
                return Ok(Some(track));
            }
            if queue.current() == Some(id) {
                return Ok(None);
            }
            Self::drop_missing(queue, id);
        }
        Ok(None)
    }

    /// Whether the library track `id` can still be played: its row and its file are there.
    pub(super) fn is_present(&self, id: TrackId) -> Result<bool, AppError> {
        Ok(self.locator.locate(id)?.is_some())
    }

    fn drop_missing(queue: &mut PlayQueue, id: TrackId) {
        queue.skip_missing(&HashSet::from([id]));
    }

    /// Every step drops a missing track, so no search takes more steps than the queue holds.
    fn most_steps(queue: &PlayQueue) -> usize {
        queue.context().track_ids.len() + queue.up_next_len() + 1
    }
}
