#![allow(dead_code)] // each test binary uses a different subset of these helpers

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const XDG_VARS: [&str; 4] = [
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
];

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Temporary directory that acts as `$HOME` with the XDG variables cleared.
/// Tests using it must run with `--test-threads=1` because it edits the process environment.
pub struct TempHome {
    root: PathBuf,
}

impl TempHome {
    pub fn new() -> Self {
        let unique = format!(
            "dropify-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&root).expect("create temp home");
        for var in XDG_VARS {
            std::env::remove_var(var);
        }
        std::env::set_var("HOME", &root);
        Self { root }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    /// Points the four XDG base directories at folders inside the temp home.
    pub fn with_xdg_vars(self) -> Self {
        for var in XDG_VARS {
            std::env::set_var(var, self.root.join("xdg").join(var));
        }
        self
    }

    pub fn xdg(&self, var: &str) -> PathBuf {
        self.root.join("xdg").join(var)
    }
}

impl Drop for TempHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
