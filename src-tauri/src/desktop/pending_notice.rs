use std::sync::Mutex;

/// A short message for the user that waits until the window can show it. A window that is
/// still being created misses events, so the UI takes the message when it loads and when told
/// one arrived; whichever comes first takes it, so it shows once.
#[derive(Debug, Default)]
pub struct PendingNotice {
    message: Mutex<Option<String>>,
}

impl PendingNotice {
    /// Keeps `message`, replacing one nobody took.
    pub fn set(&self, message: String) {
        *self
            .message
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(message);
    }

    /// The waiting message, which is then gone.
    pub fn take(&self) -> Option<String> {
        self.message
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }
}
