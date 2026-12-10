//! Ubuntu desktop integration: tray, notifications, media keys and the window title.

mod close_policy;
mod command_runner;
mod file_manager;
mod file_uri;
mod hide_state;
mod title_event;
mod title_sync_sink;
mod title_target;
mod title_updater;
mod track_lookup;
mod window_lifecycle;
mod window_title;

pub use close_policy::ClosePolicy;
pub use command_runner::{CommandRunner, SystemCommandRunner};
pub use file_manager::FileManager;
pub use file_uri::FileUri;
pub use hide_state::HideState;
pub use title_sync_sink::TitleSyncSink;
pub use title_target::TitleTarget;
pub use title_updater::TitleUpdater;
pub use track_lookup::TrackLookup;
pub use window_lifecycle::WindowLifecycle;
pub use window_title::WindowTitle;
