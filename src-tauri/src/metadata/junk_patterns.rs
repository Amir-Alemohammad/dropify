use crate::constants::junk_tags::{DEFAULT_VALUE, DIGITS_ONLY, TELEGRAM_HANDLE, URL};
use regex::Regex;
use std::sync::LazyLock;

/// The junk-tag regexes, compiled once for the whole process.
pub struct JunkPatterns {
    pub default_value: Regex,
    pub digits_only: Regex,
    pub url: Regex,
    pub telegram_handle: Regex,
}

static PATTERNS: LazyLock<JunkPatterns> = LazyLock::new(JunkPatterns::compile);

impl JunkPatterns {
    pub fn get() -> &'static JunkPatterns {
        &PATTERNS
    }

    fn compile() -> Self {
        let build = |pattern: &str| Regex::new(pattern).expect("junk tag patterns are valid");
        Self {
            default_value: build(DEFAULT_VALUE),
            digits_only: build(DIGITS_ONLY),
            url: build(URL),
            telegram_handle: build(TELEGRAM_HANDLE),
        }
    }
}
