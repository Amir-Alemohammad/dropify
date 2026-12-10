mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::TempHome;
use dropify_lib::desktop::{
    CoreObserver, DesktopNotifier, NotificationSender, NowPlayingObserver, TrackLookup,
};
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    AudioFormat, CoreEvent, NameSource, NotificationMessage, PlayerState, RepeatMode,
    SettingsPatch, Track, TrackId,
};
use dropify_lib::watcher::{NewTrackNotifier, WindowFocus};

#[derive(Default)]
struct RecordingSender {
    sent: Mutex<Vec<NotificationMessage>>,
}

impl RecordingSender {
    fn bodies(&self) -> Vec<String> {
        let sent = self.sent.lock().unwrap();
        sent.iter().map(|message| message.body.clone()).collect()
    }
}

impl NotificationSender for RecordingSender {
    fn send(&self, message: NotificationMessage) {
        self.sent.lock().unwrap().push(message);
    }
}

struct Library;

impl TrackLookup for Library {
    fn find(&self, id: TrackId) -> Option<Track> {
        (id.0 < 100).then(|| track(id.0))
    }
}

#[derive(Default)]
struct Focus(AtomicBool);

impl WindowFocus for Focus {
    fn is_focused(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

fn track(id: i64) -> Track {
    Track {
        id: TrackId(id),
        rel_path: format!("{id}.mp3"),
        file_name: format!("{id}.mp3"),
        format: AudioFormat::Mp3,
        duration_ms: 60_000,
        title: Some(format!("Song {id}")),
        title_source: NameSource::Tags,
        artist: Some("Artist".into()),
        artist_source: NameSource::Tags,
        album: None,
        cover_path: None,
        first_seen_at: 0,
        is_new: false,
        needs_tags: false,
        liked: false,
        liked_at: None,
        play_count: 0,
        last_error: None,
    }
}

struct Setup {
    _home: TempHome,
    settings: Arc<SettingsStore>,
    sender: Arc<RecordingSender>,
    focus: Arc<Focus>,
    observer: NowPlayingObserver,
}

impl Setup {
    fn new(notify_now_playing: bool) -> Self {
        let home = TempHome::new();
        let paths = AppPaths::with_root(home.path());
        paths.ensure_dirs().unwrap();
        let settings = Arc::new(SettingsStore::load(&paths));
        let sender = Arc::new(RecordingSender::default());
        let focus = Arc::new(Focus::default());
        let observer = NowPlayingObserver::new(
            sender.clone(),
            settings.clone(),
            focus.clone(),
            Arc::new(Library),
        );
        let setup = Self {
            _home: home,
            settings,
            sender,
            focus,
            observer,
        };
        setup.set_notify(notify_now_playing);
        setup
    }

    fn set_notify(&self, notify_now_playing: bool) {
        let patch = SettingsPatch {
            notify_now_playing: Some(notify_now_playing),
            ..SettingsPatch::default()
        };
        self.settings.update_patch(&patch).unwrap();
    }

    fn player(&self, current: Option<i64>, playing: bool) {
        self.observer.observe(CoreEvent::Player(PlayerState {
            current: current.map(TrackId),
            playing,
            position_ms: 0,
            duration_ms: 60_000,
            volume: 50,
            muted: false,
            shuffle: false,
            repeat: RepeatMode::Off,
            context_label: None,
        }));
    }
}

#[test]
fn a_new_track_playing_is_announced() {
    let setup = Setup::new(true);
    setup.player(Some(1), true);
    setup.player(Some(2), true);
    assert_eq!(
        setup.sender.bodies(),
        ["Song 1 — Artist", "Song 2 — Artist"]
    );
    assert_eq!(setup.sender.sent.lock().unwrap()[0].title, "Now playing");
}

#[test]
fn the_same_track_is_announced_once() {
    let setup = Setup::new(true);
    setup.player(Some(1), true);
    setup.player(Some(1), false);
    setup.player(Some(1), true);
    assert_eq!(setup.sender.bodies(), ["Song 1 — Artist"]);
}

#[test]
fn a_restored_paused_track_is_not_announced() {
    let setup = Setup::new(true);
    setup.player(Some(1), false);
    assert!(setup.sender.bodies().is_empty());
}

#[test]
fn nothing_is_announced_when_the_setting_is_off() {
    let setup = Setup::new(false);
    setup.player(Some(1), true);
    setup.set_notify(true);
    setup.player(Some(1), true);
    assert!(setup.sender.bodies().is_empty());
    setup.player(Some(2), true);
    assert_eq!(setup.sender.bodies(), ["Song 2 — Artist"]);
}

#[test]
fn nothing_is_announced_while_the_window_is_focused() {
    let setup = Setup::new(true);
    setup.focus.0.store(true, Ordering::SeqCst);
    setup.player(Some(1), true);
    assert!(setup.sender.bodies().is_empty());
}

#[test]
fn a_file_outside_the_library_or_a_missing_track_is_not_announced() {
    let setup = Setup::new(true);
    setup.player(None, true);
    setup.player(Some(500), true);
    assert!(setup.sender.bodies().is_empty());
}

#[test]
fn the_new_download_notifier_sends_the_new_tracks_text() {
    let sender = Arc::new(RecordingSender::default());
    let notifier = DesktopNotifier::new(sender.clone());
    notifier.notify(&[track(1), track(2)]);
    notifier.notify(&[]);
    assert_eq!(sender.bodies(), ["2 new tracks from Telegram"]);
}
