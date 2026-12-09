use crate::types::TrackId;

/// The tracks the owner queued by hand, played before the rest of the context (FR-005-4).
#[derive(Debug, Clone, Default)]
pub struct UpNextList {
    ids: Vec<TrackId>,
}

impl UpNextList {
    pub fn as_slice(&self) -> &[TrackId] {
        &self.ids
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Puts `ids` in front, keeping their own order ("Play next").
    pub fn push_front(&mut self, ids: &[TrackId]) {
        self.ids.splice(0..0, ids.iter().copied());
    }

    /// Puts `ids` at the end ("Add to queue").
    pub fn push_back(&mut self, ids: &[TrackId]) {
        self.ids.extend_from_slice(ids);
    }

    pub fn pop_front(&mut self) -> Option<TrackId> {
        (!self.ids.is_empty()).then(|| self.ids.remove(0))
    }

    pub fn remove(&mut self, index: usize) -> Option<TrackId> {
        (index < self.ids.len()).then(|| self.ids.remove(index))
    }

    /// Moves one entry to a new position; false when either index is out of range.
    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        if from >= self.ids.len() || to >= self.ids.len() {
            return false;
        }
        let id = self.ids.remove(from);
        self.ids.insert(to, id);
        true
    }

    /// Removes the entries up to and including `index` and returns the last of them.
    pub fn take_through(&mut self, index: usize) -> Option<TrackId> {
        (index < self.ids.len()).then(|| self.ids.drain(..=index).next_back())?
    }

    pub fn clear(&mut self) {
        self.ids.clear();
    }

    pub fn retain(&mut self, keep: impl Fn(&TrackId) -> bool) {
        self.ids.retain(keep);
    }
}
