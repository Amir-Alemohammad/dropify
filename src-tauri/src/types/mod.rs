//! Shared data types exchanged with the UI (exported to TypeScript).

mod app_error_payload;
mod settings;
mod theme_choice;

pub use app_error_payload::AppErrorPayload;
pub use settings::Settings;
pub use theme_choice::ThemeChoice;
