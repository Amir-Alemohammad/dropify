/// What closing the main window does (FR-009-3, FR-009-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseAction {
    /// Destroy the window and keep the core (and the music) running.
    Hide,
    /// Quit the app.
    Quit,
}
