/// What to do about the tray icon so that it matches the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayChange {
    Install,
    Remove,
    Keep,
}
