use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dropify_lib::desktop::{TrayIdSequence, TrayMenu, TrayPlanner, TrayPlayback, TrayPlayer};
use dropify_lib::errors::AppError;
use dropify_lib::types::{PlaybackCommand, TrayAction, TrayChange};

#[test]
fn the_play_pause_text_follows_the_player() {
    assert_eq!(TrayMenu::labels(false).play_pause, "Play");
    assert_eq!(TrayMenu::labels(true).play_pause, "Pause");
}

#[test]
fn the_other_texts_do_not_depend_on_the_player() {
    for playing in [false, true] {
        let labels = TrayMenu::labels(playing);
        assert_eq!(labels.next, "Next");
        assert_eq!(labels.show, "Show Dropify");
        assert_eq!(labels.quit, "Quit");
    }
}

#[test]
fn the_icon_is_installed_when_wanted_and_missing() {
    assert_eq!(TrayPlanner::decide(true, false), TrayChange::Install);
}

#[test]
fn the_icon_is_removed_when_unwanted_and_present() {
    assert_eq!(TrayPlanner::decide(false, true), TrayChange::Remove);
}

#[test]
fn nothing_changes_when_the_icon_already_matches_the_setting() {
    assert_eq!(TrayPlanner::decide(true, true), TrayChange::Keep);
    assert_eq!(TrayPlanner::decide(false, false), TrayChange::Keep);
}

#[test]
fn menu_ids_map_to_actions() {
    assert_eq!(
        TrayAction::from_id("tray-play"),
        Some(TrayAction::PlayPause)
    );
    assert_eq!(TrayAction::from_id("tray-next"), Some(TrayAction::Next));
    assert_eq!(TrayAction::from_id("tray-show"), Some(TrayAction::Show));
    assert_eq!(TrayAction::from_id("tray-quit"), Some(TrayAction::Quit));
    assert_eq!(TrayAction::from_id("other"), None);
}

struct BlockingPlayer {
    log: Mutex<Vec<PlaybackCommand>>,
    release: Mutex<Receiver<()>>,
}

impl TrayPlayer for BlockingPlayer {
    fn run(&self, command: PlaybackCommand) -> Result<(), AppError> {
        self.release.lock().unwrap().recv().unwrap();
        self.log.lock().unwrap().push(command);
        Ok(())
    }
}

#[test]
fn a_tray_request_returns_without_waiting_for_the_player_and_keeps_order() {
    let (release, wait) = mpsc::channel();
    let player = Arc::new(BlockingPlayer {
        log: Mutex::new(Vec::new()),
        release: Mutex::new(wait),
    });
    let playback = TrayPlayback::start(player.clone());

    let started = Instant::now();
    playback.submit(PlaybackCommand::TogglePlay);
    playback.submit(PlaybackCommand::Next);
    assert!(started.elapsed() < Duration::from_millis(200));
    assert!(player.log.lock().unwrap().is_empty());

    release.send(()).unwrap();
    release.send(()).unwrap();
    for _ in 0..100 {
        if player.log.lock().unwrap().len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        *player.log.lock().unwrap(),
        [PlaybackCommand::TogglePlay, PlaybackCommand::Next]
    );
}

#[test]
fn each_install_gets_a_new_tray_id() {
    let ids = TrayIdSequence::new();
    let first = ids.next_id();
    let second = ids.next_id();
    assert_ne!(first, second);
    assert!(first.starts_with("dropify-tray-"));
}
