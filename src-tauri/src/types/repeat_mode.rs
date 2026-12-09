use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What happens when the end of the context is reached (FR-005-6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}
