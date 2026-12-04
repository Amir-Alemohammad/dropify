//! Shared data types exchanged with the UI (exported to TypeScript).

mod app_error_payload;
mod audio_format;
mod file_entry;
mod file_stamp;
mod folder_status;
mod guessed_name;
mod library_changed;
mod name_source;
mod scan_limits;
mod scan_progress;
mod scan_report;
mod settings;
mod tag_edit;
mod theme_choice;
mod track;
mod track_details;
mod track_id;
mod track_metadata;

pub use app_error_payload::AppErrorPayload;
pub use audio_format::AudioFormat;
pub use file_entry::FileEntry;
pub use file_stamp::FileStamp;
pub use folder_status::FolderStatus;
pub use guessed_name::GuessedName;
pub use library_changed::LibraryChanged;
pub use name_source::NameSource;
pub use scan_limits::ScanLimits;
pub use scan_progress::ScanProgress;
pub use scan_report::ScanReport;
pub use settings::Settings;
pub use tag_edit::TagEdit;
pub use theme_choice::ThemeChoice;
pub use track::Track;
pub use track_details::TrackDetails;
pub use track_id::TrackId;
pub use track_metadata::TrackMetadata;
