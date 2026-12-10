//! Patterns and markers of the file-name parser (spec 003 FR-003-3, FR-003-4).

/// Characters that start a YouTube-style suffix to cut (step 2).
pub const BAR_CHARS: [char; 2] = ['｜', '|'];
/// " I Official Video/Audio/Track…" and later text (step 3).
pub const OFFICIAL_MARKER: &str =
    r"(?i)[ _]+(?:I[ _]+)?Official[ _]+(?:Video|Audio|Track|Music|Lyric)[\s\S]*$";
/// "(320)" style bitrate markers (step 3).
pub const BITRATE_MARKER: &str = r"[ _]*\((?:128|192|256|320)(?:\s*kbps)?\)";
/// "(Official Video)", "[Lyrics]" and similar bracketed markers (step 3).
pub const BRACKETED_MARKER: &str = r"(?i)[\s_]*[(\[]\s*(?:official(?:[\s_]+music)?[\s_]+(?:video|audio)|lyrics?(?:[\s_]+video)?|audio|visualizer)\s*[)\]]";
/// "[r3_cPUHGnYE]" or "[2036803112]" (step 4).
pub const BRACKET_ID: &str = r"[\s_]*\[(?:[A-Za-z0-9_-]{11}|\d{6,})\]";
/// Leading Telegram message id with underscore (step 5).
pub const LEADING_MESSAGE_ID: &str = r"^\d{6,}_";
/// Leading track number "01. ", "01 - ", "01.Song" (step 5); a dot before a digit is a decimal.
/// Group 1 holds the first title character after a joined dot.
pub const LEADING_TRACK_NUMBER: &str = r"^\d{1,3}(?:\s+-\s+|-\s+|\.\s+|\.$|\.([^\d\s]))";
/// Leading channel handle "@NewTracks - " (step 5).
pub const LEADING_CHANNEL_HANDLE: &str = r"^@\w+\s*-\s*";
/// Trailing "-" plus six or more digits (step 6).
pub const TRAILING_DASH_DIGITS: &str = r"-\d{6,}$";
/// Separator between artist and title.
pub const ARTIST_TITLE_SEPARATOR: &str = " - ";
/// Spaced en and em dashes that split like " - ".
pub const SPACED_DASHES: [&str; 2] = [" – ", " — "];
/// Characters trimmed from the start of the title after a known artist.
pub const LEADING_TITLE_JUNK: [char; 4] = ['-', '_', ' ', '\u{200C}'];
/// Titles that mean "nothing left" after a feature marker (FR-003-4).
pub const EMPTY_TITLE_WORDS: [&str; 4] = ["ft", "ft.", "feat", "feat."];
