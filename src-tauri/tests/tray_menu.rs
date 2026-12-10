use dropify_lib::desktop::{TrayMenu, TrayPlanner};
use dropify_lib::types::{TrayAction, TrayChange};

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
