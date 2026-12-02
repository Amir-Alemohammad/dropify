use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Wire form of `AppError`: what the UI receives when a command fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct AppErrorPayload {
    pub code: String,
    pub message: String,
}
