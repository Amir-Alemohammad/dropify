//! The tray icon and its menu (FR-009-7).

/// The id the tray icon is registered under, to find and remove it again.
pub const TRAY_ID: &str = "dropify-tray";
pub const TRAY_TOOLTIP: &str = "Dropify";

pub const TRAY_PLAY_ID: &str = "tray-play";
pub const TRAY_NEXT_ID: &str = "tray-next";
pub const TRAY_SHOW_ID: &str = "tray-show";
pub const TRAY_QUIT_ID: &str = "tray-quit";

pub const TRAY_PLAY_LABEL: &str = "Play";
pub const TRAY_PAUSE_LABEL: &str = "Pause";
pub const TRAY_NEXT_LABEL: &str = "Next";
pub const TRAY_SHOW_LABEL: &str = "Show Dropify";
pub const TRAY_QUIT_LABEL: &str = "Quit";

/// The light symbolic glyph at 2x (44 px); `icons/tray/dropify-tray-22.png` is the 1x copy.
pub const TRAY_ICON_PNG: &[u8] = include_bytes!("../../icons/tray/dropify-tray-44.png");
