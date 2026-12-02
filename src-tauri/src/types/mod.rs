//! Shared data types exchanged with the UI (exported to TypeScript).

mod app_error_payload;
mod audio_format;
mod file_entry;
mod scan_limits;
mod settings;
mod theme_choice;

pub use app_error_payload::AppErrorPayload;
pub use audio_format::AudioFormat;
pub use file_entry::FileEntry;
pub use scan_limits::ScanLimits;
pub use settings::Settings;
pub use theme_choice::ThemeChoice;
