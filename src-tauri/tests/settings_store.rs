mod common;

use common::TempHome;
use dropify_lib::errors::AppError;
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use dropify_lib::types::{Settings, SettingsPatch, ThemeChoice, UiPrefs};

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

#[test]
fn file_without_ui_loads_the_default_ui_prefs() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    std::fs::write(
        paths.config_dir().join("settings.toml"),
        "watched_folder = \"/music\"\n",
    )
    .expect("write older settings");

    let settings = SettingsStore::load(&paths).get();

    assert_eq!(settings.ui, UiPrefs::default());
    assert_eq!(settings.ui.last_view, "");
    assert!(settings.ui.sort_by_view.is_empty());
    assert!(settings.ui.scroll_by_view.is_empty());
}

fn sample_ui() -> UiPrefs {
    UiPrefs {
        last_view: "recent".to_owned(),
        sort_by_view: HashMap::from([("all".to_owned(), "title".to_owned())]),
        scroll_by_view: HashMap::from([("all".to_owned(), 640)]),
    }
}

#[test]
fn update_ui_saves_only_the_ui_prefs_and_survives_a_reload() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let store = SettingsStore::load(&paths);
    let mut themed = store.get();
    themed.theme = ThemeChoice::Dark;
    themed.watched_folder = "/music/inbox".to_owned();
    store.update(themed.clone()).unwrap();

    let saved = store.update_ui(sample_ui()).unwrap();

    assert_eq!(saved.ui, sample_ui());
    assert_eq!(saved.theme, ThemeChoice::Dark);
    assert_eq!(saved.watched_folder, "/music/inbox");
    assert_eq!(SettingsStore::load(&paths).get(), saved);
}

#[test]
fn update_same_folder_keeps_the_stored_ui_prefs_whatever_the_caller_sends() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let stale_snapshot = store.get();
    store.update_ui(sample_ui()).unwrap();

    let saved = store
        .update_same_folder(Settings {
            theme: ThemeChoice::Dark,
            ..stale_snapshot
        })
        .unwrap();

    assert_eq!(saved.theme, ThemeChoice::Dark);
    assert_eq!(saved.ui, sample_ui());
}

#[test]
fn update_folder_changes_only_the_watched_folder() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let store = SettingsStore::load(&paths);
    store.update_ui(sample_ui()).unwrap();

    let saved = store.update_folder("/music/inbox").unwrap();

    assert_eq!(saved.watched_folder, "/music/inbox");
    assert_eq!(saved.ui, sample_ui());
    assert_eq!(SettingsStore::load(&paths).get(), saved);
}

fn recording_listener(store: &SettingsStore) -> Arc<Mutex<Vec<Settings>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    store.subscribe(Arc::new(move |settings| {
        sink.lock().expect("sink").push(settings.clone());
    }));
    seen
}

#[test]
fn listener_sees_the_saved_settings_once_per_update() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let seen = recording_listener(&store);
    let folder = store.get().watched_folder;

    let saved = store
        .update_same_folder(Settings {
            watched_folder: folder,
            show_tray_icon: false,
            ..store.get()
        })
        .expect("update");

    assert_eq!(*seen.lock().expect("seen"), vec![saved]);
}

#[test]
fn listener_sees_every_kind_of_update() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let seen = recording_listener(&store);

    store.update(Settings::default()).expect("update");
    store.update_folder("/music").expect("update_folder");
    store.update_ui(sample_ui()).expect("update_ui");
    let folder = store.get().watched_folder;
    store
        .update_same_folder(Settings {
            watched_folder: folder,
            ..store.get()
        })
        .expect("update_same_folder");

    assert_eq!(seen.lock().expect("seen").len(), 4);
}

#[test]
fn listener_is_not_called_when_an_update_fails() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    let seen = recording_listener(&store);

    let refused = store.update(Settings {
        watched_folder: "  ".to_owned(),
        ..Settings::default()
    });
    let moved = store.update_same_folder(Settings {
        watched_folder: "/elsewhere".to_owned(),
        ..Settings::default()
    });

    assert!(refused.is_err() && moved.is_err());
    assert!(seen.lock().expect("seen").is_empty());
}

#[test]
fn file_without_the_newer_fields_loads_their_defaults() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    std::fs::write(
        paths.config_dir().join("settings.toml"),
        "watched_folder = \"/music\"\ntheme = \"Dark\"\n",
    )
    .expect("write older settings");

    let settings = SettingsStore::load(&paths).get();

    assert_eq!(settings.theme, ThemeChoice::Dark);
    assert!(settings.keep_playing_when_closed);
    assert!(settings.notify_new_downloads);
    assert!(!settings.notify_now_playing);
    assert!(settings.show_tray_icon);
    assert!(settings.inhibit_suspend);
}

#[test]
fn a_listener_may_read_and_subscribe_without_deadlock() {
    let home = TempHome::new();
    let store = Arc::new(SettingsStore::load(&paths_in(&home)));
    let inner = Arc::clone(&store);
    let reads = Arc::new(Mutex::new(0));
    let counter = Arc::clone(&reads);
    store.subscribe(Arc::new(move |_| {
        let _ = inner.get();
        inner.subscribe(Arc::new(|_| {}));
        *counter.lock().expect("counter") += 1;
    }));

    store.update_ui(sample_ui()).expect("update");

    assert_eq!(*reads.lock().expect("reads"), 1);
}

#[test]
fn a_panicking_listener_does_not_fail_the_update() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let store = SettingsStore::load(&paths);
    store.subscribe(Arc::new(|_| panic!("listener bug")));
    let seen = recording_listener(&store);

    let saved = store.update_ui(sample_ui()).expect("update survives");

    assert_eq!(SettingsStore::load(&paths).get(), saved);
    assert_eq!(seen.lock().expect("seen").len(), 1);
}

#[test]
fn two_patches_in_sequence_both_stick() {
    let home = TempHome::new();
    let paths = paths_in(&home);
    let store = SettingsStore::load(&paths);

    store
        .update_patch(&SettingsPatch {
            show_tray_icon: Some(false),
            ..SettingsPatch::default()
        })
        .expect("first");
    let saved = store
        .update_patch(&SettingsPatch {
            notify_now_playing: Some(true),
            theme: Some(ThemeChoice::Dark),
            ..SettingsPatch::default()
        })
        .expect("second");

    assert!(!saved.show_tray_icon);
    assert!(saved.notify_now_playing);
    assert_eq!(saved.theme, ThemeChoice::Dark);
    assert_eq!(SettingsStore::load(&paths).get(), saved);
}

#[test]
fn a_patch_keeps_the_folder_and_ui_prefs() {
    let home = TempHome::new();
    let store = SettingsStore::load(&paths_in(&home));
    store.update_folder("/music").expect("folder");
    store.update_ui(sample_ui()).expect("ui");

    let saved = store
        .update_patch(&SettingsPatch {
            inhibit_suspend: Some(false),
            ..SettingsPatch::default()
        })
        .expect("patch");

    assert_eq!(saved.watched_folder, "/music");
    assert_eq!(saved.ui, sample_ui());
    assert!(!saved.inhibit_suspend);
}
