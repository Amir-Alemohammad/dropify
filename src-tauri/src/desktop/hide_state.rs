use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the main window was closed on purpose to keep playing in the background.
#[derive(Debug, Default)]
pub struct HideState {
    hidden: AtomicBool,
}

impl HideState {
    pub fn new() -> Self {
        Self::default()
    }

    /// The window is being closed to the background.
    pub fn hide(&self) {
        self.hidden.store(true, Ordering::SeqCst);
    }

    /// The window is shown again.
    pub fn clear(&self) {
        self.hidden.store(false, Ordering::SeqCst);
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden.load(Ordering::SeqCst)
    }

    /// An exit request with no `code` comes from the last window closing; it is kept from
    /// ending the app while the window was closed on purpose. An explicit exit (Quit) has a
    /// code and always goes through.
    pub fn prevents_exit(&self, code: Option<i32>) -> bool {
        code.is_none() && self.is_hidden()
    }
}
