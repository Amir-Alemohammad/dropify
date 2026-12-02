//! Patterns of tag values that carry no information (spec 003 FR-003-2).

/// Default placeholder values: "Unknown", "Unknown Artist", "<unknown>", "Track 1".."Track 99".
pub const DEFAULT_VALUE: &str = r"(?i)^(?:unknown(?:\s+artist)?|<unknown>|track\s+[1-9]\d?)$";
/// A value made of digits (Latin, Persian, Arabic-Indic) and whitespace only.
pub const DIGITS_ONLY: &str = r"^[\p{Nd}\s]+$";
/// A URL: scheme, `www.`, or a bare domain with a common TLD (including `t.me`).
pub const URL: &str = r"(?i)(?:https?://|www\.|\b[a-z0-9-]+(?:\.[a-z0-9-]+)*\.(?:com|net|org|ir|me|io|info|biz|co|tv|fm|ru|de|uk)\b)";
/// A value that starts with a Telegram handle ("@name").
pub const TELEGRAM_HANDLE: &str = r"^@\w+";
