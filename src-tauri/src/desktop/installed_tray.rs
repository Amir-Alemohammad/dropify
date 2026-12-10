use tauri::menu::MenuItem;

/// The tray icon that is showing: the id it was registered under (unique per install) and
/// its Play/Pause item.
pub struct InstalledTray {
    pub id: String,
    pub play_pause: MenuItem<tauri::Wry>,
}
