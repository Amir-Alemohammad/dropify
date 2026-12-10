use std::sync::atomic::{AtomicU32, Ordering};

use crate::constants::tray::TRAY_ID_PREFIX;

/// Hands out a new tray icon id for each install. The AppIndicator library never releases
/// the D-Bus object of a removed icon (dropping it only sets it passive), so a second icon
/// with the same id fails to register. A fresh id gives it its own object path.
pub struct TrayIdSequence {
    next: AtomicU32,
}

impl TrayIdSequence {
    pub fn new() -> Self {
        Self {
            next: AtomicU32::new(1),
        }
    }

    pub fn next_id(&self) -> String {
        format!(
            "{TRAY_ID_PREFIX}-{}",
            self.next.fetch_add(1, Ordering::SeqCst)
        )
    }
}

impl Default for TrayIdSequence {
    fn default() -> Self {
        Self::new()
    }
}
