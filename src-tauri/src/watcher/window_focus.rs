/// Whether the user is looking at the main window.
pub trait WindowFocus: Send + Sync {
    fn is_focused(&self) -> bool;
}

/// A window that always counts as focused, so nothing is notified (tests, and the default
/// until the real window is known).
pub struct AlwaysFocused;

impl WindowFocus for AlwaysFocused {
    fn is_focused(&self) -> bool {
        true
    }
}
