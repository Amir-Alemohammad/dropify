use std::env;
use std::path::{Path, PathBuf};

use crate::constants::paths::{
    APP_DIR_NAME, DEFAULT_CACHE_HOME, DEFAULT_CONFIG_HOME, DEFAULT_DATA_HOME, DEFAULT_STATE_HOME,
    HOME_VAR, ROOT_CACHE_DIR, ROOT_CONFIG_DIR, ROOT_DATA_DIR, ROOT_STATE_DIR, XDG_CACHE_HOME_VAR,
    XDG_CONFIG_HOME_VAR, XDG_DATA_HOME_VAR, XDG_STATE_HOME_VAR,
};
use crate::constants::tag_writing::TAG_BACKUP_DIR_NAME;
use crate::errors::AppError;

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
    /// Fails when a directory has neither an absolute XDG variable nor an absolute `$HOME`.
    pub fn from_env() -> Result<Self, AppError> {
        Ok(Self {
            data_dir: Self::resolve(XDG_DATA_HOME_VAR, DEFAULT_DATA_HOME)?,
            config_dir: Self::resolve(XDG_CONFIG_HOME_VAR, DEFAULT_CONFIG_HOME)?,
            state_dir: Self::resolve(XDG_STATE_HOME_VAR, DEFAULT_STATE_HOME)?,
            cache_dir: Self::resolve(XDG_CACHE_HOME_VAR, DEFAULT_CACHE_HOME)?,
        })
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

    /// Where copies of files are kept while their tags are written (FR-003-9).
    pub fn tag_backup_dir(&self) -> PathBuf {
        self.cache_dir.join(TAG_BACKUP_DIR_NAME)
    }

    /// Creates all four directories.
    pub fn ensure_dirs(&self) -> Result<(), AppError> {
        [
            &self.data_dir,
            &self.config_dir,
            &self.state_dir,
            &self.cache_dir,
        ]
        .into_iter()
        .try_for_each(std::fs::create_dir_all)?;
        Ok(())
    }

    fn resolve(xdg_var: &str, home_default: &str) -> Result<PathBuf, AppError> {
        let base = match Self::absolute_env_path(xdg_var) {
            Some(path) => path,
            None => Self::home_dir()?.join(home_default),
        };
        Ok(base.join(APP_DIR_NAME))
    }

    /// XDG requires variable values to be absolute; relative or empty ones are ignored.
    fn absolute_env_path(var: &str) -> Option<PathBuf> {
        env::var_os(var)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    }

    /// The absolute `$HOME` directory.
    pub fn home_dir() -> Result<PathBuf, AppError> {
        Self::absolute_env_path(HOME_VAR).ok_or_else(|| {
            AppError::Folder(format!(
                "cannot locate application folders: {HOME_VAR} is unset or not an absolute path"
            ))
        })
    }
}
