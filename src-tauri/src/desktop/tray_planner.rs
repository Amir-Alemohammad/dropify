use crate::types::TrayChange;

/// Decides what the setting asks of the tray icon.
pub struct TrayPlanner;

impl TrayPlanner {
    pub fn decide(wanted: bool, installed: bool) -> TrayChange {
        match (wanted, installed) {
            (true, false) => TrayChange::Install,
            (false, true) => TrayChange::Remove,
            _ => TrayChange::Keep,
        }
    }
}
