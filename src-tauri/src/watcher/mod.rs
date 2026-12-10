//! Watched-folder monitoring that feeds the library.

mod candidate;
mod decode_probe;
mod download_settler;
mod folder_poller;
mod folder_snapshot;
mod folder_watcher;
mod native_watch;
mod new_tracks_sink;
mod pending_downloads;
mod watch_controller;
mod watch_event_mapper;
mod watch_failure;
mod watch_health;
mod watch_loop;
mod watch_message;
mod watch_source;
mod watcher_deps;

pub use decode_probe::{DecodeProbe, PlayableProbe};
pub use download_settler::DownloadSettler;
pub use folder_poller::FolderPoller;
pub use folder_snapshot::{FolderSnapshot, SnapshotChanges};
pub use folder_watcher::FolderWatcher;
pub use native_watch::NativeWatch;
pub use new_tracks_sink::{NewTracksSink, NoopNewTracksSink};
pub use pending_downloads::PendingDownloads;
pub use watch_controller::FolderWatchController;
pub use watch_event_mapper::WatchEventMapper;
pub use watch_failure::WatchFailure;
pub use watch_health::WatchHealth;
pub use watcher_deps::WatcherDeps;
