use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ThemeChoice, UiPrefs};
use crate::constants::paths::DEFAULT_WATCHED_SUBPATH;
use crate::paths::AppPaths;

/// User preferences stored in `settings.toml`. Missing fields fall back to their defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct Settings {
    pub watched_folder: String,
    pub theme: ThemeChoice,
    pub keep_playing_when_closed: bool,
    pub notify_new_downloads: bool,
    pub notify_now_playing: bool,
    pub show_tray_icon: bool,
    pub inhibit_suspend: bool,
    pub ui: UiPrefs,
}

impl Default for Settings {
    /// The watched folder is resolved from `$HOME` now; it is not created.
    fn default() -> Self {
        let home = AppPaths::home_dir().unwrap_or_default();
        Self {
            watched_folder: home
                .join(DEFAULT_WATCHED_SUBPATH)
                .to_string_lossy()
                .into_owned(),
            theme: ThemeChoice::System,
            keep_playing_when_closed: true,
            notify_new_downloads: true,
            notify_now_playing: false,
            show_tray_icon: true,
            inhibit_suspend: true,
            ui: UiPrefs::default(),
        }
    }
}
