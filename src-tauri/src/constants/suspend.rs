//! Keeping the computer awake while music plays (FR-009-12, R109).

/// GNOME's session manager, which gsd-power asks before it suspends an idle computer.
pub const GNOME_SESSION_SERVICE: &str = "org.gnome.SessionManager";
pub const GNOME_SESSION_PATH: &str = "/org/gnome/SessionManager";
pub const GNOME_SESSION_INTERFACE: &str = "org.gnome.SessionManager";
pub const GNOME_INHIBIT_METHOD: &str = "Inhibit";
pub const GNOME_UNINHIBIT_METHOD: &str = "Uninhibit";
pub const GNOME_APP_ID: &str = "dropify";
/// No window: the inhibition belongs to the app, not to a toplevel.
pub const GNOME_TOPLEVEL_XID: u32 = 0;
/// Inhibit suspending only; idle (8) is not used, so the screen may still lock and blank.
pub const GNOME_INHIBIT_SUSPEND_FLAG: u32 = 4;

/// systemd-logind, the fallback when the GNOME session manager is not on the bus.
pub const LOGIND_SERVICE: &str = "org.freedesktop.login1";
pub const LOGIND_PATH: &str = "/org/freedesktop/login1";
pub const LOGIND_INTERFACE: &str = "org.freedesktop.login1.Manager";
pub const LOGIND_INHIBIT_METHOD: &str = "Inhibit";
pub const LOGIND_WHAT: &str = "sleep";
pub const LOGIND_WHO: &str = "Dropify";
pub const LOGIND_MODE: &str = "block";

/// Why the computer stays awake, as the session shows it.
pub const INHIBIT_REASON: &str = "Playing music";

/// The longest quit waits for the inhibition to be given back. The session manager and logind
/// drop it anyway when Dropify's connection and descriptors close with the process.
pub const SHUT_DOWN_WAIT_MS: u64 = 500;
