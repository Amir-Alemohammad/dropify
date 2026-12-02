use super::junk_patterns::JunkPatterns;
use crate::search::TextNormalizer;

/// Drops tag values that carry no information (spec 003 FR-003-2).
#[derive(Debug, Clone, Copy, Default)]
pub struct JunkTagFilter;

impl JunkTagFilter {
    /// The trimmed title, or `None` when it is junk or equals the file stem.
    pub fn clean_title(value: &str, file_stem: &str) -> Option<String> {
        let trimmed = Self::clean_text(value)?;
        let same_as_stem =
            TextNormalizer::normalize(&trimmed) == TextNormalizer::normalize(file_stem);
        (!same_as_stem).then_some(trimmed)
    }

    /// The trimmed artist, or `None` when it is junk.
    pub fn clean_artist(value: &str) -> Option<String> {
        Self::clean_text(value)
    }

    /// The trimmed text of any tag field, or `None` when it is junk.
    pub fn clean_text(value: &str) -> Option<String> {
        let trimmed = value.trim();
        (!trimmed.is_empty() && !Self::is_junk(trimmed)).then(|| trimmed.to_owned())
    }

    fn is_junk(trimmed: &str) -> bool {
        let patterns = JunkPatterns::get();
        patterns.default_value.is_match(trimmed)
            || patterns.digits_only.is_match(trimmed)
            || patterns.url.is_match(trimmed)
            || patterns.telegram_handle.is_match(trimmed)
    }
}
