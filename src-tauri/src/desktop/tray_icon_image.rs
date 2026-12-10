use tauri::image::Image;
use tracing::warn;

use crate::constants::tray::TRAY_ICON_PNG;

/// The tray glyph, decoded from the PNG built into the app.
pub struct TrayIconImage;

impl TrayIconImage {
    pub fn load() -> Option<Image<'static>> {
        match image::load_from_memory(TRAY_ICON_PNG) {
            Ok(decoded) => {
                let rgba = decoded.into_rgba8();
                let (width, height) = rgba.dimensions();
                Some(Image::new_owned(rgba.into_raw(), width, height))
            }
            Err(error) => {
                warn!(%error, "cannot read the tray icon");
                None
            }
        }
    }
}
