//! Desktop notifications (FR-004-7, FR-009-8). The new-download texts mirror the UI's
//! `NEW_TRACKS_LABELS`.

/// The application name the notification service shows.
pub const NOTIFICATION_APP_NAME: &str = "Dropify";
/// The app icon, by its installed icon name.
pub const NOTIFICATION_ICON: &str = "dropify";
/// The desktop entry the notifications belong to.
pub const NOTIFICATION_DESKTOP_ENTRY: &str = "dropify";

pub const NEW_TRACKS_TITLE: &str = "New from Telegram";
/// Follows the count: "3 new tracks from Telegram".
pub const NEW_TRACKS_MANY_SUFFIX: &str = "new tracks from Telegram";
/// Follows the file name of a download that has no usable name.
pub const NEEDS_NAME_SUFFIX: &str = " · needs a name";
pub const NOW_PLAYING_TITLE: &str = "Now playing";
/// Between a title and its artist.
pub const TITLE_ARTIST_SEPARATOR: &str = " — ";
