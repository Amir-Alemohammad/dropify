use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where a displayed title or artist came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum NameSource {
    Override,
    Tags,
    Guess,
    FileName,
}
