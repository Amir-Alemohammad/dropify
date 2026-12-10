mod common;

use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::TempHome;
use dropify_lib::desktop::{CoreObserver, SuspendBackend, SuspendInhibitor, SuspendObserver};
use dropify_lib::errors::AppError;
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{CoreEvent, InhibitHandle, PlayerState, RepeatMode, SettingsPatch};

/// Counts the inhibitions it hands out and the ones given back; no D-Bus.
#[derive(Default)]
struct FakeBackend {
    log: Mutex<Vec<String>>,
    next_cookie: Mutex<u32>,
    failing: bool,
    /// While `true`, `inhibit` waits, like a D-Bus call that does not answer.
    stalled: Arc<(Mutex<bool>, Condvar)>,
}

impl FakeBackend {
    fn failing() -> Self {
        Self {
            failing: true,
            ..Self::default()
        }
    }

    fn stall(&self) {
        *self.stalled.0.lock().unwrap() = true;
    }

    fn unstall(&self) {
        *self.stalled.0.lock().unwrap() = false;
        self.stalled.1.notify_all();
    }

    fn wait_while_stalled(&self) {
        let (flag, wake) = &*self.stalled;
        let _stalled = wake
            .wait_while(flag.lock().unwrap(), |stalled| *stalled)
            .unwrap();
    }

    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    fn held(&self) -> usize {
        let count = |prefix: &str| self.log().iter().filter(|e| e.starts_with(prefix)).count();
        count("inhibit") - count("release")
    }
}

impl SuspendBackend for FakeBackend {
    fn inhibit(&self) -> Result<InhibitHandle, AppError> {
        if self.failing {
            self.log.lock().unwrap().push("failed".into());
            return Err(AppError::Internal("no session bus".into()));
        }
        self.wait_while_stalled();
        let mut cookie = self.next_cookie.lock().unwrap();
        *cookie += 1;
        self.log.lock().unwrap().push(format!("inhibit {cookie}"));
        Ok(InhibitHandle::Cookie(*cookie))
    }

    fn release(&self, handle: InhibitHandle) {
        if let InhibitHandle::Cookie(cookie) = handle {
            self.log.lock().unwrap().push(format!("release {cookie}"));
        }
    }
}

struct Setup {
    _home: TempHome,
    backend: Arc<FakeBackend>,
    settings: Arc<SettingsStore>,
    observer: SuspendObserver,
    inhibitor: Arc<SuspendInhibitor>,
}

impl Setup {
    fn new(inhibit_suspend: bool) -> Self {
        Self::with_backend(inhibit_suspend, FakeBackend::default())
    }

    fn with_backend(inhibit_suspend: bool, backend: FakeBackend) -> Self {
        let home = TempHome::new();
        let paths = AppPaths::with_root(home.path());
        paths.ensure_dirs().unwrap();
        let settings = Arc::new(SettingsStore::load(&paths));
        let backend = Arc::new(backend);
        let inhibitor = Arc::new(SuspendInhibitor::new(backend.clone(), settings.clone()));
        let setup = Self {
            _home: home,
            backend,
            settings,
            observer: SuspendObserver::new(inhibitor.clone()),
            inhibitor,
        };
        setup.set_inhibit(inhibit_suspend);
        setup
    }

    fn set_inhibit(&self, inhibit_suspend: bool) {
        let patch = SettingsPatch {
            inhibit_suspend: Some(inhibit_suspend),
            ..SettingsPatch::default()
        };
        self.settings.update_patch(&patch).unwrap();
        self.observer.observe(CoreEvent::SettingsChanged);
    }

    fn player(&self, playing: bool) {
        self.observer.observe(player_state(playing));
    }
}

fn player_state(playing: bool) -> CoreEvent {
    CoreEvent::Player(PlayerState {
        current: None,
        playing,
        position_ms: 0,
        duration_ms: 60_000,
        volume: 50,
        muted: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        context_label: None,
    })
}

#[test]
fn playing_inhibits_suspend_once() {
    let setup = Setup::new(true);
    setup.player(true);
    assert_eq!(setup.backend.log(), ["inhibit 1"]);
}

#[test]
fn more_player_states_while_playing_do_not_inhibit_again() {
    let setup = Setup::new(true);
    setup.player(true);
    setup.player(true);
    setup.observer.observe(CoreEvent::Position(5_000));
    setup.observer.observe(CoreEvent::SettingsChanged);
    assert_eq!(setup.backend.log(), ["inhibit 1"]);
}

#[test]
fn pausing_releases_the_inhibition() {
    let setup = Setup::new(true);
    setup.player(true);
    setup.player(false);
    assert_eq!(setup.backend.log(), ["inhibit 1", "release 1"]);
    setup.player(true);
    assert_eq!(setup.backend.log(), ["inhibit 1", "release 1", "inhibit 2"]);
}

#[test]
fn nothing_is_inhibited_when_the_setting_is_off() {
    let setup = Setup::new(false);
    setup.player(true);
    setup.player(false);
    assert!(setup.backend.log().is_empty());
}

#[test]
fn turning_the_setting_off_while_playing_releases() {
    let setup = Setup::new(true);
    setup.player(true);
    setup.set_inhibit(false);
    assert_eq!(setup.backend.log(), ["inhibit 1", "release 1"]);
}

#[test]
fn turning_the_setting_on_while_playing_inhibits() {
    let setup = Setup::new(false);
    setup.player(true);
    setup.set_inhibit(true);
    assert_eq!(setup.backend.log(), ["inhibit 1"]);
}

#[test]
fn shutting_down_releases_and_keeps_it_released() {
    let setup = Setup::new(true);
    setup.player(true);
    setup.inhibitor.shut_down();
    setup.player(true);
    setup.set_inhibit(true);
    assert_eq!(setup.backend.log(), ["inhibit 1", "release 1"]);
}

#[test]
fn dropping_the_inhibitor_releases() {
    let Setup {
        _home,
        backend,
        settings: _settings,
        observer,
        inhibitor,
    } = Setup::new(true);
    observer.observe(player_state(true));
    drop(observer);
    drop(inhibitor);
    assert_eq!(backend.log(), ["inhibit 1", "release 1"]);
    assert_eq!(backend.held(), 0);
}

#[test]
fn a_failed_inhibition_is_not_retried_until_playback_starts_again() {
    let setup = Setup::with_backend(true, FakeBackend::failing());
    setup.player(true);
    setup.player(true);
    assert_eq!(setup.backend.log(), ["failed"]);
    setup.player(false);
    setup.player(true);
    assert_eq!(setup.backend.log(), ["failed", "failed"]);
}

#[test]
fn shutting_down_does_not_wait_for_a_stalled_dbus_call() {
    let setup = Setup::new(true);
    setup.backend.stall();
    let playing = {
        let inhibitor = setup.inhibitor.clone();
        thread::spawn(move || inhibitor.set_playing(true))
    };
    thread::sleep(Duration::from_millis(100));

    let (done, finished) = mpsc::channel();
    let inhibitor = setup.inhibitor.clone();
    thread::spawn(move || {
        inhibitor.shut_down();
        let _ = done.send(());
    });
    let returned = finished.recv_timeout(Duration::from_secs(2));

    setup.backend.unstall();
    playing.join().unwrap();
    assert!(returned.is_ok(), "quit waited on the stalled D-Bus call");
}

#[test]
fn a_stalled_inhibition_that_finishes_after_shut_down_is_released() {
    let setup = Setup::new(true);
    setup.backend.stall();
    let playing = {
        let inhibitor = setup.inhibitor.clone();
        thread::spawn(move || inhibitor.set_playing(true))
    };
    thread::sleep(Duration::from_millis(100));
    let shutting_down = {
        let inhibitor = setup.inhibitor.clone();
        thread::spawn(move || inhibitor.shut_down())
    };
    thread::sleep(Duration::from_millis(100));

    setup.backend.unstall();
    playing.join().unwrap();
    shutting_down.join().unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while setup.backend.held() != 0 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(setup.backend.log(), ["inhibit 1", "release 1"]);
}
