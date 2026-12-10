/// The texts of the tray menu items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayLabels {
    pub play_pause: &'static str,
    pub next: &'static str,
    pub show: &'static str,
    pub quit: &'static str,
}
