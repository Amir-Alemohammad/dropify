//! Ubuntu desktop integration: tray, notifications, media keys and the window title.

mod title_sync_sink;
mod title_target;
mod title_updater;
mod track_lookup;
mod window_title;

pub use title_sync_sink::TitleSyncSink;
pub use title_target::TitleTarget;
pub use title_updater::TitleUpdater;
pub use track_lookup::TrackLookup;
pub use window_title::WindowTitle;
