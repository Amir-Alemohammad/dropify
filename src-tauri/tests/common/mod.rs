#![allow(dead_code)] // each test binary uses a different subset of these helpers

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

const XDG_VARS: [&str; 4] = [
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
];

static COUNTER: AtomicUsize = AtomicUsize::new(0);
static ENV_LOCK: Mutex<()> = Mutex::new(());
const SAVED_VARS: [&str; 5] = [
    "HOME",
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
];

/// Temporary directory that acts as `$HOME` with the XDG variables cleared.
/// Holds a process-wide lock for its lifetime (the environment is shared) and restores the
/// previous `HOME` and XDG values on drop.
pub struct TempHome {
    root: PathBuf,
    saved: Vec<(&'static str, Option<OsString>)>,
    _lock: MutexGuard<'static, ()>,
}

impl TempHome {
    pub fn new() -> Self {
        let lock = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let saved = SAVED_VARS
            .iter()
            .map(|var| (*var, std::env::var_os(var)))
            .collect();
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
        Self {
            root,
            saved,
            _lock: lock,
        }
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
        for (var, value) in &self.saved {
            match value {
                Some(value) => std::env::set_var(var, value),
                None => std::env::remove_var(var),
            }
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Path of a file under `tests/fixtures/audio/`.
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/audio")
        .join(name)
}

/// Copies a fixture to `dest`, creating parent folders.
pub fn copy_fixture(name: &str, dest: &Path) {
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    std::fs::copy(fixture(name), dest).unwrap();
}

pub mod embedded_picture;
pub mod fake_clock;
pub mod fake_metadata_source;
pub mod handmade_id3_tag;
pub mod null_audio_output;
pub mod null_device;
pub mod null_device_state;
pub mod null_renderer;
pub mod null_stream;
pub mod recording_sink;
pub mod silence_gap_meter;
