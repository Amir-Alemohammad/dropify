mod common;

use common::TempHome;
use dropify_lib::errors::AppError;
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{Settings, ThemeChoice};

fn paths_in(home: &TempHome) -> AppPaths {
    let paths = AppPaths::with_root(home.path());
    paths.ensure_dirs().expect("ensure_dirs");
    paths
}

#[test]
fn missing_file_gives_defaults() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let settings = store.get();

    assert_eq!(
        settings.watched_folder,
        home.path()
            .join("Downloads/Telegram Desktop")
            .to_string_lossy()
    );
    assert_eq!(settings.theme, ThemeChoice::System);
    assert!(settings.keep_playing_when_closed);
    assert!(settings.notify_new_downloads);
    assert!(!settings.notify_now_playing);
    assert!(settings.show_tray_icon);
    assert!(settings.inhibit_suspend);
}

#[test]
fn defaults_never_create_the_watched_folder() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));

    assert!(!std::path::Path::new(&store.get().watched_folder).exists());
}

#[test]
fn update_persists_and_reloads() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let store = SettingsStore::load(&paths);
    let mut changed = store.get();
    changed.theme = ThemeChoice::Dark;
    changed.notify_now_playing = true;
    changed.watched_folder = "/music/inbox".to_owned();

    let saved = store.update(changed.clone()).expect("update");

    assert_eq!(saved, changed);
    assert_eq!(store.get(), changed);
    assert_eq!(SettingsStore::load(&paths).get(), changed);
    assert!(!paths.config_dir().join("settings.toml.tmp").exists());
}

#[test]
fn update_rejects_an_empty_watched_folder() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let mut invalid = store.get();
    invalid.watched_folder = "  ".to_owned();

    assert!(store.update(invalid).is_err());
}

#[test]
fn file_missing_newer_fields_uses_defaults_for_them() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    std::fs::write(
        paths.config_dir().join("settings.toml"),
        "theme = \"Light\"\n",
    )
    .expect("write partial settings");

    let settings = SettingsStore::load(&paths).get();

    assert_eq!(settings.theme, ThemeChoice::Light);
    assert!(settings.keep_playing_when_closed);
    assert!(settings.inhibit_suspend);
}

#[test]
fn corrupt_file_is_renamed_and_defaults_are_used() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let file = paths.config_dir().join("settings.toml");
    std::fs::write(&file, "theme = = broken").expect("write corrupt settings");

    let store = SettingsStore::load(&paths);

    assert_eq!(store.get().theme, ThemeChoice::System);
    assert!(!file.exists());
    assert_eq!(
        std::fs::read_to_string(paths.config_dir().join("settings.toml.bad")).expect("bad file"),
        "theme = = broken"
    );
}

#[test]
fn update_same_folder_saves_other_settings_but_refuses_another_folder() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let store = SettingsStore::load(&paths);
    let current = store.get();

    let themed = store
        .update_same_folder(Settings {
            theme: ThemeChoice::Dark,
            ..current.clone()
        })
        .unwrap();
    let moved = store.update_same_folder(Settings {
        watched_folder: "/somewhere/else".to_owned(),
        ..current.clone()
    });

    assert_eq!(themed.theme, ThemeChoice::Dark);
    match moved {
        Err(AppError::InvalidInput(message)) => assert!(message.contains("choose_folder")),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
    let stored = SettingsStore::load(&paths).get();
    assert_eq!(stored.watched_folder, current.watched_folder);
    assert_eq!(stored.theme, ThemeChoice::Dark);
}

#[test]
fn update_same_folder_accepts_the_same_folder_spelled_with_a_trailing_slash() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let current = store.get();

    let saved = store.update_same_folder(Settings {
        watched_folder: format!("{}/", current.watched_folder),
        ..current
    });

    assert!(saved.is_ok(), "{saved:?}");
}
