mod common;

use common::TempHome;
use dropify_lib::paths::AppPaths;
use dropify_lib::types::AppLocations;

#[test]
fn xdg_variables_decide_the_four_folders() {
    let home = TempHome::new().with_xdg_vars();
    let paths = AppPaths::from_env().expect("from_env");

    assert_eq!(paths.data_dir(), home.xdg("XDG_DATA_HOME").join("dropify"));
    assert_eq!(
        paths.config_dir(),
        home.xdg("XDG_CONFIG_HOME").join("dropify")
    );
    assert_eq!(
        paths.state_dir(),
        home.xdg("XDG_STATE_HOME").join("dropify")
    );
    assert_eq!(
        paths.cache_dir(),
        home.xdg("XDG_CACHE_HOME").join("dropify")
    );
}

#[test]
fn folders_fall_back_to_home_defaults() {
    let home = TempHome::new();
    let paths = AppPaths::from_env().expect("from_env");

    assert_eq!(paths.data_dir(), home.path().join(".local/share/dropify"));
    assert_eq!(paths.config_dir(), home.path().join(".config/dropify"));
    assert_eq!(paths.state_dir(), home.path().join(".local/state/dropify"));
    assert_eq!(paths.cache_dir(), home.path().join(".cache/dropify"));
}

#[test]
fn ensure_dirs_creates_all_four_folders() {
    let home = TempHome::new().with_xdg_vars();
    let paths = AppPaths::from_env().expect("from_env");

    paths.ensure_dirs().expect("ensure_dirs");

    for dir in [
        paths.data_dir(),
        paths.config_dir(),
        paths.state_dir(),
        paths.cache_dir(),
    ] {
        assert!(dir.is_dir(), "{} should exist", dir.display());
    }
    drop(home);
}

#[test]
fn with_root_places_every_folder_under_the_root() {
    let home = TempHome::new();
    let paths = AppPaths::with_root(home.path());

    assert_eq!(paths.data_dir(), home.path().join("data/dropify"));
    assert_eq!(paths.config_dir(), home.path().join("config/dropify"));
    assert_eq!(paths.state_dir(), home.path().join("state/dropify"));
    assert_eq!(paths.cache_dir(), home.path().join("cache/dropify"));
}

#[test]
fn from_env_fails_when_home_is_unset_and_no_xdg_variable_applies() {
    let home = TempHome::new();
    std::env::remove_var("HOME");

    let error = AppPaths::from_env().expect_err("must not build relative paths");

    assert_eq!(error.code(), "folder");
    assert!(error.to_string().contains("HOME"), "{error}");
    drop(home);
}

#[test]
fn locations_name_the_config_data_and_cache_folders() {
    let home = TempHome::new();
    let paths = AppPaths::with_root(home.path());

    let locations = AppLocations::from(&paths);

    assert_eq!(locations.config, paths.config_dir().to_string_lossy());
    assert_eq!(locations.data, paths.data_dir().to_string_lossy());
    assert_eq!(locations.cache, paths.cache_dir().to_string_lossy());
}
