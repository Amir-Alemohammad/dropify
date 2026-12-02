use crate::constants::name_rules::{
    BITRATE_MARKER, BRACKETED_MARKER, BRACKET_ID, LEADING_CHANNEL_HANDLE, LEADING_MESSAGE_ID,
    LEADING_TRACK_NUMBER, OFFICIAL_MARKER, TRAILING_DASH_DIGITS,
};
use regex::Regex;
use std::sync::LazyLock;

/// The name-rule regexes, compiled once for the whole process.
pub struct NamePatterns {
    pub official_marker: Regex,
    pub bitrate_marker: Regex,
    pub bracketed_marker: Regex,
    pub bracket_id: Regex,
    pub leading_message_id: Regex,
    pub leading_track_number: Regex,
    pub leading_channel_handle: Regex,
    pub trailing_dash_digits: Regex,
}

static PATTERNS: LazyLock<NamePatterns> = LazyLock::new(NamePatterns::compile);

impl NamePatterns {
    pub fn get() -> &'static NamePatterns {
        &PATTERNS
    }

    fn compile() -> Self {
        let build = |pattern: &str| Regex::new(pattern).expect("name rule patterns are valid");
        Self {
            official_marker: build(OFFICIAL_MARKER),
            bitrate_marker: build(BITRATE_MARKER),
            bracketed_marker: build(BRACKETED_MARKER),
            bracket_id: build(BRACKET_ID),
            leading_message_id: build(LEADING_MESSAGE_ID),
            leading_track_number: build(LEADING_TRACK_NUMBER),
            leading_channel_handle: build(LEADING_CHANNEL_HANDLE),
            trailing_dash_digits: build(TRAILING_DASH_DIGITS),
        }
    }
}
