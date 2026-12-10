use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::paths::AppPaths;

/// The folders Dropify keeps its own files in, as shown on the settings screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppLocations {
    pub config: String,
    pub data: String,
    pub cache: String,
}

impl From<&AppPaths> for AppLocations {
    fn from(paths: &AppPaths) -> Self {
        Self {
            config: paths.config_dir().to_string_lossy().into_owned(),
            data: paths.data_dir().to_string_lossy().into_owned(),
            cache: paths.cache_dir().to_string_lossy().into_owned(),
        }
    }
}
