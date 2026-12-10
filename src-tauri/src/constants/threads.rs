//! Names of the threads Dropify starts.

/// The thread that owns the audio output and plays tracks.
pub const AUDIO_THREAD_NAME: &str = "dropify-audio";
/// The thread that drains the audio engine's events into the player.
pub const PLAYER_EVENTS_THREAD_NAME: &str = "dropify-player-events";
/// The thread that saves the playing session now and then.
pub const SESSION_AUTOSAVE_THREAD_NAME: &str = "dropify-session-autosave";
/// The thread that saves the session soon after a volume or mute change.
pub const VOLUME_SAVE_THREAD_NAME: &str = "dropify-volume-save";
/// The thread that sets the window title when the player state changes.
pub const WINDOW_TITLE_THREAD_NAME: &str = "dropify-window-title";
/// The thread that watches the music folder and settles new downloads.
pub const FOLDER_WATCHER_THREAD_NAME: &str = "folder-watcher";
/// The thread that starts the folder watcher and then the library.
pub const STARTUP_THREAD_NAME: &str = "dropify-startup";
/// The thread that tells the MPRIS clients (sound menu, media keys) of player changes.
pub const MPRIS_THREAD_NAME: &str = "dropify-mpris";
/// The thread that keeps the tray menu's Play/Pause label in step with the player.
pub const TRAY_THREAD_NAME: &str = "dropify-tray";
/// The thread that runs the tray's Play/Pause and Next requests.
pub const TRAY_PLAYBACK_THREAD_NAME: &str = "dropify-tray-playback";
/// The thread that hands notifications to the desktop's notification service.
pub const NOTIFICATIONS_THREAD_NAME: &str = "dropify-notifications";
/// The thread that announces the track that starts playing.
pub const NOW_PLAYING_THREAD_NAME: &str = "dropify-now-playing";
/// The thread that keeps the computer awake while music plays.
pub const SUSPEND_THREAD_NAME: &str = "dropify-suspend";
