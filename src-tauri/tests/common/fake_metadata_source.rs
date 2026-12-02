use std::path::{Path, PathBuf};
use std::sync::Mutex;

use dropify_lib::errors::AppError;
use dropify_lib::library::TrackMetadataSource;
use dropify_lib::types::TrackMetadata;

type ReadHook = Box<dyn Fn(&Path) + Send + Sync>;

/// Metadata source that records every read; the title is the file name.
#[derive(Default)]
pub struct FakeMetadataSource {
    reads: Mutex<Vec<PathBuf>>,
    hook: Mutex<Option<ReadHook>>,
}

impl FakeMetadataSource {
    pub fn read_count(&self) -> usize {
        self.reads.lock().unwrap().len()
    }

    pub fn reset(&self) {
        self.reads.lock().unwrap().clear();
    }

    /// Runs `hook` on every read, e.g. to change the file while it is being read.
    pub fn on_read(&self, hook: impl Fn(&Path) + Send + Sync + 'static) {
        *self.hook.lock().unwrap() = Some(Box::new(hook));
    }

    pub fn clear_hook(&self) {
        *self.hook.lock().unwrap() = None;
    }
}

impl TrackMetadataSource for FakeMetadataSource {
    fn read(&self, abs_path: &Path, file_name: &str) -> Result<TrackMetadata, AppError> {
        self.reads.lock().unwrap().push(abs_path.to_path_buf());
        if let Some(hook) = self.hook.lock().unwrap().as_ref() {
            hook(abs_path);
        }
        Ok(TrackMetadata {
            title: Some(file_name.to_owned()),
            duration_ms: 3_000,
            ..TrackMetadata::default()
        })
    }
}
