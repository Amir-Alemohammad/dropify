use std::env;
use std::io;
use std::path::{Path, PathBuf};

use crate::constants::paths::{
    APP_DIR_NAME, DEFAULT_CACHE_HOME, DEFAULT_CONFIG_HOME, DEFAULT_DATA_HOME, DEFAULT_STATE_HOME,
    HOME_VAR, ROOT_CACHE_DIR, ROOT_CONFIG_DIR, ROOT_DATA_DIR, ROOT_STATE_DIR, XDG_CACHE_HOME_VAR,
    XDG_CONFIG_HOME_VAR, XDG_DATA_HOME_VAR, XDG_STATE_HOME_VAR,
};

/// The four per-user directories Dropify writes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    data_dir: PathBuf,
    config_dir: PathBuf,
    state_dir: PathBuf,
    cache_dir: PathBuf,
}

impl AppPaths {
    /// Resolves the directories from the XDG variables, falling back to `$HOME` defaults.
    pub fn from_env() -> Self {
        Self {
            data_dir: Self::resolve(XDG_DATA_HOME_VAR, DEFAULT_DATA_HOME),
            config_dir: Self::resolve(XDG_CONFIG_HOME_VAR, DEFAULT_CONFIG_HOME),
            state_dir: Self::resolve(XDG_STATE_HOME_VAR, DEFAULT_STATE_HOME),
            cache_dir: Self::resolve(XDG_CACHE_HOME_VAR, DEFAULT_CACHE_HOME),
        }
    }

    /// Places all directories under `root`, independent of the environment (test seam).
    pub fn with_root(root: &Path) -> Self {
        let app_dir = |name: &str| root.join(name).join(APP_DIR_NAME);
        Self {
            data_dir: app_dir(ROOT_DATA_DIR),
            config_dir: app_dir(ROOT_CONFIG_DIR),
            state_dir: app_dir(ROOT_STATE_DIR),
            cache_dir: app_dir(ROOT_CACHE_DIR),
        }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// Creates all four directories. Task 3 switches the error type to `AppError`.
    pub fn ensure_dirs(&self) -> io::Result<()> {
        [
            &self.data_dir,
            &self.config_dir,
            &self.state_dir,
            &self.cache_dir,
        ]
        .into_iter()
        .try_for_each(std::fs::create_dir_all)
    }

    fn resolve(xdg_var: &str, home_default: &str) -> PathBuf {
        let base =
            Self::absolute_env_path(xdg_var).unwrap_or_else(|| Self::home_dir().join(home_default));
        base.join(APP_DIR_NAME)
    }

    /// XDG requires variable values to be absolute; relative or empty ones are ignored.
    fn absolute_env_path(var: &str) -> Option<PathBuf> {
        env::var_os(var)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    }

    fn home_dir() -> PathBuf {
        env::var_os(HOME_VAR).map(PathBuf::from).unwrap_or_default()
    }
}
