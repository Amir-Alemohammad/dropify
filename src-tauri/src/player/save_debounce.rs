/// Counts ticks down from the last change, so a burst of changes leads to one save once the
/// changes stop.
pub(super) struct SaveDebounce {
    delay_ticks: u32,
    ticks_left: Option<u32>,
}

impl SaveDebounce {
    pub(super) fn new(delay_ticks: u32) -> Self {
        Self {
            delay_ticks,
            ticks_left: None,
        }
    }

    /// A change: the wait starts again.
    pub(super) fn changed(&mut self) {
        self.ticks_left = Some(self.delay_ticks);
    }

    /// One tick passed; true when the save is due now. A due save is cleared.
    pub(super) fn tick(&mut self) -> bool {
        let Some(left) = self.ticks_left else {
            return false;
        };
        let left = left.saturating_sub(1);
        self.ticks_left = (left > 0).then_some(left);
        left == 0
    }
}
