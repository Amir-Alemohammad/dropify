use std::sync::Mutex;

/// The moment after which a first-seen track counts as "New" (unix seconds). It is fixed by
/// the previous session's last scan, or, in a first-ever session, by the start of the first
/// scan that finishes (R103); once set it never moves.
#[derive(Default)]
pub struct NewBaseline(Mutex<Option<i64>>);

impl NewBaseline {
    pub fn starting_at(at: Option<i64>) -> Self {
        Self(Mutex::new(at))
    }

    pub fn get(&self) -> Option<i64> {
        *self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Sets the baseline unless one exists already.
    pub fn set_if_unset(&self, at: i64) {
        let mut value = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        value.get_or_insert(at);
    }
}
