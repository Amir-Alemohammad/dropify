//! Writes every shared type to `src/types/generated/` (via `export_to` on each type).

use dropify_lib::types::{AppErrorPayload, Settings, ThemeChoice};
use ts_rs::{Config, TS};

#[test]
fn export_shared_types() {
    let config = Config::from_env();
    AppErrorPayload::export_all(&config).expect("export AppErrorPayload");
    ThemeChoice::export_all(&config).expect("export ThemeChoice");
    Settings::export_all(&config).expect("export Settings");
}
