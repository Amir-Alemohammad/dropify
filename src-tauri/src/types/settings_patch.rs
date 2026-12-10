use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Settings, ThemeChoice};

/// A change to the toggles and the theme: only the fields that are set are applied.
/// The watched folder and the UI prefs have their own paths and are not part of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "../../src/types/generated/")]
#[ts(optional_fields)]
pub struct SettingsPatch {
    pub theme: Option<ThemeChoice>,
    pub keep_playing_when_closed: Option<bool>,
    pub notify_new_downloads: Option<bool>,
    pub notify_now_playing: Option<bool>,
    pub show_tray_icon: Option<bool>,
    pub inhibit_suspend: Option<bool>,
}

impl SettingsPatch {
    /// `settings` with every field this patch sets replaced.
    pub fn applied_to(&self, settings: &Settings) -> Settings {
        Settings {
            theme: self.theme.unwrap_or(settings.theme),
            keep_playing_when_closed: self
                .keep_playing_when_closed
                .unwrap_or(settings.keep_playing_when_closed),
            notify_new_downloads: self
                .notify_new_downloads
                .unwrap_or(settings.notify_new_downloads),
            notify_now_playing: self
                .notify_now_playing
                .unwrap_or(settings.notify_now_playing),
            show_tray_icon: self.show_tray_icon.unwrap_or(settings.show_tray_icon),
            inhibit_suspend: self.inhibit_suspend.unwrap_or(settings.inhibit_suspend),
            ..settings.clone()
        }
    }
}
