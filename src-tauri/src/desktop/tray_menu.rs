use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;
use tracing::warn;

use super::{
    CoreEventHub, InstalledTray, TrayCommands, TrayIconImage, TrayIdSequence, TrayObserver,
    TrayPlanner,
};
use crate::constants::threads::TRAY_THREAD_NAME;
use crate::constants::tray::{
    TRAY_NEXT_ID, TRAY_NEXT_LABEL, TRAY_PAUSE_LABEL, TRAY_PLAY_ID, TRAY_PLAY_LABEL, TRAY_QUIT_ID,
    TRAY_QUIT_LABEL, TRAY_SHOW_ID, TRAY_SHOW_LABEL, TRAY_TOOLTIP,
};
use crate::settings::SettingsStore;
use crate::types::{TrayAction, TrayChange, TrayLabels};

/// The tray icon in the top bar and its menu: Play/Pause, Next, Show Dropify and Quit
/// (FR-009-7). It is installed while the `show_tray_icon` setting is on and removed, for real,
/// when it goes off. Everything that touches the icon runs on the main thread.
///
/// On Ubuntu the icon is an AppIndicator: a click opens the menu and no click event reaches
/// the app, so there is no left-click action. "Show Dropify" brings the window back.
pub struct TrayMenu {
    handle: AppHandle,
    settings: Arc<SettingsStore>,
    commands: Arc<TrayCommands>,
    /// Whether the player is playing, from the last player state: it picks the Play/Pause
    /// label, also for an icon installed later.
    playing: AtomicBool,
    ids: TrayIdSequence,
    /// The icon that is showing, if any. Only touched on the main thread.
    installed: Mutex<Option<InstalledTray>>,
}

impl TrayMenu {
    pub fn new(
        handle: AppHandle,
        settings: Arc<SettingsStore>,
        commands: TrayCommands,
    ) -> Arc<Self> {
        Arc::new(Self {
            handle,
            settings,
            commands: Arc::new(commands),
            playing: AtomicBool::new(false),
            ids: TrayIdSequence::new(),
            installed: Mutex::new(None),
        })
    }

    /// The menu item texts for a player that is `playing` or not.
    pub fn labels(playing: bool) -> TrayLabels {
        TrayLabels {
            play_pause: if playing {
                TRAY_PAUSE_LABEL
            } else {
                TRAY_PLAY_LABEL
            },
            next: TRAY_NEXT_LABEL,
            show: TRAY_SHOW_LABEL,
            quit: TRAY_QUIT_LABEL,
        }
    }

    /// Shows the icon if the setting is on, and keeps it matching the setting and the
    /// player from now on.
    pub fn start(self: &Arc<Self>, hub: &CoreEventHub) {
        let tray = self.clone();
        self.settings
            .subscribe(Arc::new(move |_| tray.reconcile_later()));
        hub.register(TRAY_THREAD_NAME, Arc::new(TrayObserver::new(self.clone())));
        self.reconcile_later();
    }

    /// Records whether the player is playing and updates the Play/Pause text.
    pub fn set_playing(self: &Arc<Self>, playing: bool) {
        if self.playing.swap(playing, Ordering::SeqCst) != playing {
            self.run_on_main_thread(|tray| tray.show_play_pause_label());
        }
    }

    fn reconcile_later(self: &Arc<Self>) {
        self.run_on_main_thread(|tray| tray.reconcile());
    }

    fn run_on_main_thread(self: &Arc<Self>, work: impl FnOnce(&Self) + Send + 'static) {
        let tray = self.clone();
        if let Err(error) = self.handle.run_on_main_thread(move || work(&tray)) {
            warn!(%error, "cannot update the tray icon");
        }
    }

    /// Installs or removes the icon to match the setting. The listener's snapshot is not
    /// trusted: listeners can run out of order (R112), so the setting is read here.
    fn reconcile(&self) {
        let wanted = self.settings.get().show_tray_icon;
        let installed = self.lock_installed().is_some();
        match TrayPlanner::decide(wanted, installed) {
            TrayChange::Install => self.install(),
            TrayChange::Remove => self.remove(),
            TrayChange::Keep => {}
        }
    }

    fn install(&self) {
        if let Err(error) = self.build_icon() {
            warn!(%error, "cannot show the tray icon");
        }
    }

    fn build_icon(&self) -> tauri::Result<()> {
        let id = self.ids.next_id();
        let labels = Self::labels(self.playing.load(Ordering::SeqCst));
        let play_pause = self.item(TRAY_PLAY_ID, labels.play_pause)?;
        let next = self.item(TRAY_NEXT_ID, labels.next)?;
        let show = self.item(TRAY_SHOW_ID, labels.show)?;
        let quit = self.item(TRAY_QUIT_ID, labels.quit)?;
        let separator = PredefinedMenuItem::separator(&self.handle)?;
        let menu = Menu::with_items(
            &self.handle,
            &[&play_pause, &next, &show, &separator, &quit],
        )?;
        let commands = self.commands.clone();
        let mut builder = TrayIconBuilder::with_id(id.as_str())
            .tooltip(TRAY_TOOLTIP)
            .menu(&menu)
            .on_menu_event(move |_app, event| {
                if let Some(action) = TrayAction::from_id(event.id().as_ref()) {
                    commands.run(action);
                }
            });
        match TrayIconImage::load().or_else(|| self.handle.default_window_icon().cloned()) {
            Some(image) => builder = builder.icon(image),
            None => warn!("the tray icon has no image"),
        }
        builder.build(&self.handle)?;
        *self.lock_installed() = Some(InstalledTray { id, play_pause });
        Ok(())
    }

    fn item(&self, id: &str, text: &str) -> tauri::Result<MenuItem<tauri::Wry>> {
        MenuItem::with_id(&self.handle, id, text, true, None::<&str>)
    }

    /// Drops the icon: the app's tray registry holds it, so it must be removed from there
    /// for it to leave the top bar. The library keeps its (passive) object; a later install
    /// uses a new id so it does not collide with it.
    fn remove(&self) {
        if let Some(tray) = self.lock_installed().take() {
            drop(self.handle.remove_tray_by_id(tray.id.as_str()));
        }
    }

    fn show_play_pause_label(&self) {
        let labels = Self::labels(self.playing.load(Ordering::SeqCst));
        if let Some(tray) = self.lock_installed().as_ref() {
            if let Err(error) = tray.play_pause.set_text(labels.play_pause) {
                warn!(%error, "cannot update the tray Play/Pause text");
            }
        }
    }

    fn lock_installed(&self) -> std::sync::MutexGuard<'_, Option<InstalledTray>> {
        self.installed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
