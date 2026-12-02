//! Writes every shared type to `src/types/generated/` (via `export_to` on each type).

use dropify_lib::types::AppErrorPayload;
use ts_rs::{Config, TS};

#[test]
fn export_shared_types() {
    AppErrorPayload::export_all(&Config::from_env()).expect("export AppErrorPayload");
}
