use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What the UI remembers between runs: the open view, each view's sort and each list's scroll.
/// Keys are view ids and values are the UI's own names; the UI replaces any it does not know.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct UiPrefs {
    /// Empty until a view has been opened; the UI then starts on its default view.
    pub last_view: String,
    pub sort_by_view: HashMap<String, String>,
    pub scroll_by_view: HashMap<String, u32>,
}
