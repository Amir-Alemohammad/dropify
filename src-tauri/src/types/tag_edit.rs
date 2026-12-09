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
    /// Also write `file_title` and `file_artist` into the file's tags.
    pub write_to_file: bool,
    /// The title as the editor shows it (guessed values included); written into the file
    /// when `write_to_file` is set. Not an override. Blank or missing leaves the file's title.
    #[serde(default)]
    pub file_title: Option<String>,
    /// The artist as the editor shows it; the same rules as `file_title`.
    #[serde(default)]
    pub file_artist: Option<String>,
}
