//! What is remembered about the main window between openings (size, place, maximized).

use tauri_plugin_window_state::StateFlags;

/// Size, position and maximized state. Not `VISIBLE`: a window closed to the background
/// must never come back hidden. Not decorations or fullscreen: Dropify does not change them.
pub const WINDOW_STATE_FLAGS: StateFlags = StateFlags::SIZE
    .union(StateFlags::POSITION)
    .union(StateFlags::MAXIMIZED);
