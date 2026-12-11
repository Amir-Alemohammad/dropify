use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::{App, AppHandle, Builder, Manager, RunEvent, Window, WindowEvent, Wry};

use super::{AppQuitter, AppState, Logger, LoggerSlot, ServiceHandle};
use crate::commands;
use crate::constants::db::DB_FILE_NAME;
use crate::constants::threads::{
    MPRIS_THREAD_NAME, NOW_PLAYING_THREAD_NAME, STARTUP_THREAD_NAME, SUSPEND_THREAD_NAME,
    WINDOW_TITLE_THREAD_NAME,
};
use crate::constants::window_title::MAIN_WINDOW_LABEL;
use crate::db::Database;
use crate::desktop::{
    CoreEventHub, DbusSuspendBackend, DesktopNotifier, FreedesktopNotifications, MprisObserver,
    NotificationSender, NowPlayingObserver, OpenFileLauncher, PendingNotice, SuspendInhibitor,
    SuspendObserver, TitleObserver, TrayCommands, TrayMenu, TrayPlayback, WindowGeometry,
    WindowLifecycle,
};
use crate::errors::AppError;
use crate::events::{EventEmitter, EventSink};
use crate::library::LibraryService;
use crate::metadata::TagBackupOrphans;
use crate::paths::AppPaths;
use crate::settings::SettingsStore;
use crate::types::{CloseAction, CoreEvent};

/// Assembles the Tauri builder: state, setup hooks and (later) commands and plugins.
#[derive(Debug, Default)]
pub struct AppBuilder;

impl AppBuilder {
    pub fn new() -> Self {
        Self
    }

    pub fn build(self, builder: Builder<Wry>) -> Builder<Wry> {
        builder
            .setup(|app| {
                let title_observer = Arc::new(TitleObserver::new(Arc::new(app.handle().clone())));
                let hub = Arc::new(CoreEventHub::new(Arc::new(app.handle().clone())));
                let lifecycle = Arc::new(WindowLifecycle::new(app.handle().clone(), hub.clone()));
                app.manage(lifecycle.clone());
                app.manage(Arc::new(PendingNotice::default()));
                let notifications: Arc<dyn NotificationSender> =
                    Arc::new(FreedesktopNotifications::start());
                let state =
                    Self::create_state(app, hub.clone(), lifecycle.clone(), notifications.clone())?;
                let library = state.library.clone();
                if let Ok(service) = library.service() {
                    title_observer.bind(service.catalog());
                    hub.register(WINDOW_TITLE_THREAD_NAME, title_observer.clone());
                }
                Self::publish_settings_changes(&state, &hub);
                Self::start_mpris(app.handle(), &state, &hub);
                Self::start_now_playing(&state, &hub, notifications, lifecycle.clone());
                Self::start_suspend_inhibitor(app, &state, &hub);
                Self::start_tray(app.handle(), &state, &hub, lifecycle);
                app.manage(state);
                Self::start_library_in_background(app.handle().clone(), library);
                Ok(())
            })
            // First among the plugins, as the plugin requires: a second launch shows this
            // instance's window instead of starting another player, or plays the files it was given.
            .plugin(tauri_plugin_single_instance::init(|handle, args, cwd| {
                let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
                let opened = OpenFileLauncher::new(handle.clone()).open(&args, Path::new(&cwd));
                if !opened {
                    Self::show_main_window(handle);
                }
            }))
            .plugin(tauri_plugin_dialog::init())
            .plugin(WindowGeometry::plugin())
            .on_window_event(Self::on_window_event)
            .invoke_handler(tauri::generate_handler![
                commands::app::app_version,
                commands::app::app_paths,
                commands::app::quit_app,
                commands::app::take_pending_notice,
                commands::settings::get_settings,
                commands::settings::update_settings,
                commands::settings::update_settings_patch,
                commands::settings::update_ui_prefs,
                commands::library::get_folder_status,
                commands::library::choose_folder,
                commands::library::rescan,
                commands::library::list_tracks,
                commands::library::show_in_folder,
                commands::tags::get_track_details,
                commands::tags::save_tag_edit,
                commands::tags::reset_tag_edit,
                commands::player::play_context,
                commands::player::toggle_play,
                commands::player::toggle_play_in_context,
                commands::player::play,
                commands::player::pause,
                commands::player::next,
                commands::player::previous,
                commands::player::seek,
                commands::player::set_volume,
                commands::player::toggle_mute,
                commands::player::set_shuffle,
                commands::player::cycle_repeat,
                commands::player::play_next,
                commands::player::enqueue,
                commands::player::remove_up_next,
                commands::player::move_up_next,
                commands::player::clear_up_next,
                commands::player::jump_to,
                commands::player::get_player_state,
                commands::player::get_queue,
                commands::playlists::toggle_like,
                commands::playlists::list_playlists,
                commands::playlists::create_playlist,
                commands::playlists::rename_playlist,
                commands::playlists::delete_playlist,
                commands::playlists::add_to_playlist,
                commands::playlists::remove_from_playlist,
                commands::playlists::move_in_playlist,
                commands::playlists::move_playlist,
            ])
    }

    /// Handles run-loop events: the last window closing does not end the app while it was
    /// closed to the background; on exit the session is saved and the log flushed.
    pub fn on_run_event(handle: &AppHandle<Wry>, event: RunEvent) {
        match event {
            RunEvent::ExitRequested { code, api, .. } => {
                let held = handle
                    .try_state::<Arc<WindowLifecycle>>()
                    .is_some_and(|lifecycle| lifecycle.prevents_exit(code));
                if held {
                    api.prevent_exit();
                }
            }
            RunEvent::Exit => AppQuitter::new(handle.clone()).shut_down(),
            _ => {}
        }
    }

    fn on_window_event(window: &Window<Wry>, event: &WindowEvent) {
        if window.label() == MAIN_WINDOW_LABEL
            && matches!(event, WindowEvent::CloseRequested { .. })
        {
            Self::main_window_closing(window.app_handle());
        }
    }

    /// Closing keeps playing in the background or quits (FR-009-3, FR-009-4). On `Hide` the
    /// close goes on, so the WebView and its processes end.
    fn main_window_closing(handle: &AppHandle<Wry>) {
        let (Some(lifecycle), Some(state)) = (
            handle.try_state::<Arc<WindowLifecycle>>(),
            handle.try_state::<AppState>(),
        ) else {
            return;
        };
        WindowGeometry::new(handle.clone()).save();
        let playing = state
            .player
            .service()
            .and_then(|player| player.get_player_state())
            .is_ok_and(|player| player.playing);
        let keep_playing = state.settings.get().keep_playing_when_closed;
        if lifecycle.close_requested(playing, keep_playing) == CloseAction::Quit {
            AppQuitter::new(handle.clone()).quit();
        }
    }

    /// Shows (or creates again) the main window, once the app is set up.
    fn show_main_window(handle: &AppHandle<Wry>) {
        if let Some(lifecycle) = handle.try_state::<Arc<WindowLifecycle>>() {
            lifecycle.show();
        }
    }

    /// Exports the player for media keys and the sound menu (FR-009-1). Without the database
    /// there is no player, and so no MPRIS.
    fn start_mpris(handle: &AppHandle<Wry>, state: &AppState, hub: &CoreEventHub) {
        if let (Ok(player), Ok(library)) = (state.player.service(), state.library.service()) {
            let observer =
                MprisObserver::new(player.clone(), library.catalog(), Arc::new(handle.clone()));
            hub.register(MPRIS_THREAD_NAME, Arc::new(observer));
        }
    }

    /// Tells the observers that follow a setting to read it again (R110, R112).
    fn publish_settings_changes(state: &AppState, hub: &Arc<CoreEventHub>) {
        let hub = hub.clone();
        state
            .settings
            .subscribe(Arc::new(move |_| hub.publish(CoreEvent::SettingsChanged)));
    }

    /// Announces the track that starts playing while the window is not in front (FR-009-8).
    fn start_now_playing(
        state: &AppState,
        hub: &CoreEventHub,
        notifications: Arc<dyn NotificationSender>,
        lifecycle: Arc<WindowLifecycle>,
    ) {
        if let Ok(library) = state.library.service() {
            let observer = NowPlayingObserver::new(
                notifications,
                state.settings.clone(),
                lifecycle,
                library.catalog(),
            );
            hub.register(NOW_PLAYING_THREAD_NAME, Arc::new(observer));
        }
    }

    /// Keeps the computer awake while music plays (FR-009-12). Managed, so that quitting
    /// releases it.
    fn start_suspend_inhibitor(app: &App<Wry>, state: &AppState, hub: &CoreEventHub) {
        let inhibitor = Arc::new(SuspendInhibitor::new(
            Arc::new(DbusSuspendBackend::default()),
            state.settings.clone(),
        ));
        app.manage(inhibitor.clone());
        hub.register(
            SUSPEND_THREAD_NAME,
            Arc::new(SuspendObserver::new(inhibitor)),
        );
    }

    /// Shows the tray icon (when the setting is on) and keeps it in step with the setting and
    /// the player (FR-009-7).
    fn start_tray(
        handle: &AppHandle<Wry>,
        state: &AppState,
        hub: &CoreEventHub,
        lifecycle: Arc<WindowLifecycle>,
    ) {
        let commands = TrayCommands::new(
            handle.clone(),
            TrayPlayback::start(Arc::new(state.player.clone())),
            lifecycle,
        );
        TrayMenu::new(handle.clone(), state.settings.clone(), commands).start(hub);
    }

    /// Starts the watcher, then the library, on one background thread so that the walk the
    /// watcher does first does not delay the window. The order matters (R97): downloads already
    /// going on must be pending before the start-up scan walks the folder.
    fn start_library_in_background(handle: AppHandle<Wry>, library: ServiceHandle<LibraryService>) {
        let spawned = std::thread::Builder::new()
            .name(STARTUP_THREAD_NAME.to_owned())
            .spawn(move || {
                Self::start_watcher(&handle);
                if let Ok(service) = library.service() {
                    service.start();
                }
                Self::open_startup_files(&handle);
            });
        if let Err(error) = spawned {
            tracing::error!("cannot start the library thread: {error}");
        }
    }

    /// Plays the file the first launch was asked to open, once the stored library is sent.
    fn open_startup_files(handle: &AppHandle<Wry>) {
        let args: Vec<OsString> = std::env::args_os().collect();
        let cwd = std::env::current_dir().unwrap_or_default();
        OpenFileLauncher::new(handle.clone()).open(&args, &cwd);
    }

    /// Starts watching the stored folder, without waiting for the start-up scan.
    fn start_watcher(handle: &AppHandle<Wry>) {
        let Some(state) = handle.try_state::<AppState>() else {
            return;
        };
        if let Ok(watcher) = state.watcher.service() {
            watcher.start(PathBuf::from(state.settings.get().watched_folder));
        }
    }

    /// Builds every service, sending events through `events_sink`; each later spec adds its wiring here.
    fn create_state(
        app: &App<Wry>,
        events_sink: Arc<dyn EventSink>,
        focus: Arc<WindowLifecycle>,
        notifications: Arc<dyn NotificationSender>,
    ) -> Result<AppState, AppError> {
        let paths = AppPaths::from_env()?;
        paths.ensure_dirs()?;
        app.manage(LoggerSlot::new(Logger::init(&paths)?));
        TagBackupOrphans::new(paths.tag_backup_dir()).log();
        let settings = SettingsStore::load(&paths);
        let events = EventEmitter::new(events_sink);
        let database = Database::open(&paths.data_dir().join(DB_FILE_NAME));
        if let Err(error) = &database {
            tracing::error!("could not open the library database: {error}");
        }
        Ok(AppState::with_window_focus(
            paths,
            settings,
            events,
            database,
            focus,
            Arc::new(DesktopNotifier::new(notifications)),
        ))
    }
}
