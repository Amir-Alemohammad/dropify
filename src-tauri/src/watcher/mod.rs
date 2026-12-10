//! Watched-folder monitoring that feeds the library.

mod candidate;
mod decode_probe;
mod download_settler;
mod pending_downloads;

pub use decode_probe::{DecodeProbe, PlayableProbe};
pub use download_settler::DownloadSettler;
pub use pending_downloads::PendingDownloads;
