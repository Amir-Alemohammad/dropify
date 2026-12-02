use super::{KnownArtists, NamePatterns};
use crate::constants::formats::SUPPORTED_EXTENSIONS;
use crate::constants::name_rules::{
    ARTIST_TITLE_SEPARATOR, BAR_CHARS, EMPTY_TITLE_WORDS, LEADING_TITLE_JUNK, SPACED_DASHES,
};
use crate::search::TextNormalizer;
use crate::types::GuessedName;
use std::sync::Arc;

/// Guesses artist and title from a raw file name (spec 003 FR-003-3, FR-003-4).
pub struct NameParser {
    known_artists: Arc<KnownArtists>,
    patterns: &'static NamePatterns,
}

impl NameParser {
    pub fn new(known_artists: Arc<KnownArtists>) -> Self {
        Self {
            known_artists,
            patterns: NamePatterns::get(),
        }
    }

    pub fn parse(&self, file_name: &str) -> GuessedName {
        match self.clean(file_name) {
            Some(cleaned) => self.split(&cleaned),
            None => GuessedName::default(),
        }
    }

    /// FR-003-3 steps 1-8; `None` when nothing but digits remains.
    fn clean(&self, file_name: &str) -> Option<String> {
        let name = Self::strip_extension(file_name);
        let name = Self::cut_at_bar(name);
        let name = self.cut_quality_markers(name);
        let name = self.remove_bracket_ids(&name);
        let name = self.remove_leading_ids(&name);
        let name = self
            .patterns
            .trailing_dash_digits
            .replace(&name, "")
            .into_owned();
        let name = Self::tidy_separators(&name);
        (!Self::is_only_digits(&name)).then_some(name)
    }

    /// Step 1.
    fn strip_extension(file_name: &str) -> &str {
        match file_name.rsplit_once('.') {
            Some((stem, ext)) if SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()) => {
                stem
            }
            _ => file_name,
        }
    }

    /// Step 2.
    fn cut_at_bar(name: &str) -> &str {
        name.split(BAR_CHARS).next().unwrap_or(name)
    }

    /// Step 3.
    fn cut_quality_markers(&self, name: &str) -> String {
        let name = self.patterns.official_marker.replace(name, "");
        let name = self.patterns.bracketed_marker.replace_all(&name, "");
        self.patterns
            .bitrate_marker
            .replace_all(&name, "")
            .into_owned()
    }

    /// Step 4: keeps bracketed words that are plain letters (for example `[Remix]`).
    fn remove_bracket_ids(&self, name: &str) -> String {
        self.patterns
            .bracket_id
            .replace_all(name, |caps: &regex::Captures| {
                let found = &caps[0];
                if found
                    .chars()
                    .any(|c| c.is_ascii_digit() || c == '_' || c == '-')
                {
                    String::new()
                } else {
                    found.to_owned()
                }
            })
            .into_owned()
    }

    /// Step 5.
    fn remove_leading_ids(&self, name: &str) -> String {
        let name = self.patterns.leading_message_id.replace(name, "");
        let name = self.patterns.leading_track_number.replace(&name, "$1");
        self.patterns
            .leading_channel_handle
            .replace(&name, "")
            .into_owned()
    }

    /// Step 7: `_-_` to ` - `, `_` to space, collapse ASCII spaces, trim a trailing `-`.
    fn tidy_separators(name: &str) -> String {
        let mut spaced = name
            .replace("_-_", ARTIST_TITLE_SEPARATOR)
            .replace('_', " ");
        for dash in SPACED_DASHES {
            spaced = spaced.replace(dash, ARTIST_TITLE_SEPARATOR);
        }
        let collapsed = spaced
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        collapsed.trim_end_matches('-').trim_end().to_owned()
    }

    /// Step 8.
    fn is_only_digits(name: &str) -> bool {
        name.chars()
            .all(|c| c.is_numeric() || c.is_ascii_whitespace())
    }

    /// FR-003-4.
    fn split(&self, cleaned: &str) -> GuessedName {
        if let Some((artist, title)) = cleaned.split_once(ARTIST_TITLE_SEPARATOR) {
            return Self::guess(artist, Self::remove_repeated_artist(artist, title));
        }
        match self.split_known_artist(cleaned) {
            Some((artist, title)) => Self::guess(&artist, &title),
            None => Self::guess("", cleaned),
        }
    }

    fn remove_repeated_artist<'a>(artist: &str, mut title: &'a str) -> &'a str {
        while let Some((first, rest)) = title.split_once(ARTIST_TITLE_SEPARATOR) {
            if !first.eq_ignore_ascii_case(artist) {
                break;
            }
            title = rest;
        }
        title
    }

    /// Splits a known artist off the front; `None` when the name equals the
    /// artist (it is then the title) or no known artist matches.
    fn split_known_artist(&self, name: &str) -> Option<(String, String)> {
        let artist = self.known_artists.match_prefix(name)?;
        let target = TextNormalizer::normalize(&artist);
        let rest = name
            .char_indices()
            .map(|(i, c)| i + c.len_utf8())
            .find(|&end| TextNormalizer::normalize(&name[..end]) == target)
            .map(|end| name[end..].trim_start_matches(LEADING_TITLE_JUNK))?;
        (!rest.is_empty()).then(|| (artist, rest.to_owned()))
    }

    fn guess(artist: &str, title: &str) -> GuessedName {
        GuessedName {
            artist: Self::non_empty(artist),
            title: Self::non_empty(title).filter(|t| !Self::is_feature_word(t)),
        }
    }

    fn non_empty(text: &str) -> Option<String> {
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    fn is_feature_word(title: &str) -> bool {
        EMPTY_TITLE_WORDS.contains(&title.to_lowercase().as_str())
    }
}
