use crate::constants::text_normalization::{
    ARABIC_INDIC_ZERO, ARABIC_KAF, ARABIC_YEH, DIGIT_COUNT, HARAKAT, PERSIAN_KAF, PERSIAN_YEH,
    PERSIAN_ZERO, SEPARATOR_CHARS, SUPERSCRIPT_ALEF, TATWEEL,
};

/// Folds text so that spelling variants compare equal (spec 003 AC-003-1).
///
/// Persian marks are stripped directly, so no Unicode decomposition is needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextNormalizer;

impl TextNormalizer {
    /// Lower-cases, unifies Arabic/Persian letters and digits, turns `_`, `-`
    /// and ZWNJ into spaces, drops diacritics and tatweel, collapses spaces.
    pub fn normalize(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut pending_space = false;
        for ch in text.chars().flat_map(char::to_lowercase) {
            if Self::is_stripped(ch) {
                continue;
            }
            if ch.is_whitespace() || SEPARATOR_CHARS.contains(&ch) {
                pending_space = !out.is_empty();
                continue;
            }
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(Self::fold(ch));
        }
        out
    }

    fn is_stripped(ch: char) -> bool {
        ch == TATWEEL || ch == SUPERSCRIPT_ALEF || HARAKAT.contains(&ch)
    }

    fn fold(ch: char) -> char {
        match ch {
            ARABIC_YEH => PERSIAN_YEH,
            ARABIC_KAF => PERSIAN_KAF,
            _ => Self::ascii_digit(ch).unwrap_or(ch),
        }
    }

    fn ascii_digit(ch: char) -> Option<char> {
        [ARABIC_INDIC_ZERO, PERSIAN_ZERO].iter().find_map(|zero| {
            let offset = (ch as u32).checked_sub(*zero)?;
            (offset < DIGIT_COUNT)
                .then(|| char::from_digit(offset, 10))
                .flatten()
        })
    }
}
