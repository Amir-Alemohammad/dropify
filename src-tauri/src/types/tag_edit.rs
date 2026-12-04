use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::TrackId;

/// A title and artist the user typed for one track. A missing or blank field removes that
/// override field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct TagEdit {
    pub track_id: TrackId,
    pub title: Option<String>,
    pub artist: Option<String>,
    /// Also write the values into the file's tags (not acted on until the tag writer exists).
    pub write_to_file: bool,
}
