use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Which colour theme the UI uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}
