use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where a play context came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum ContextKind {
    All,
    Recent,
    Liked,
    NeedsTags,
    Artist { name: String },
    Playlist { id: i64 },
    Search { query: String },
}
