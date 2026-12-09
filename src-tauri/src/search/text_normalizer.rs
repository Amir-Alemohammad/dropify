use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::constants::text_normalization::{
    ALEF_MAKSURA, ARABIC_AE, ARABIC_INDIC_ZERO, ARABIC_KAF, ARABIC_YEH, DIGIT_COUNT, HEH,
    PERSIAN_KAF, PERSIAN_YEH, PERSIAN_ZERO, SEPARATOR_CHARS, TATWEEL,
};

/// Folds text so that spelling variants compare equal (FR-006-10).
///
/// The rules and their order match the TypeScript twin
/// (`src/services/library/TextNormalizer.ts`); both read
/// `docs/design/normalization-cases.json` in their tests.
///
/// The result is a comparison key only, never display text: NFKD also folds
/// hamza and madda (آ, أ, إ to ا), ligatures and fullwidth forms. Known
/// parity gaps outside Persian/English names: JS `toLowerCase` applies final
/// sigma and Rust does not; `\s` and `char::is_whitespace` differ on U+FEFF
/// and U+0085.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextNormalizer;

impl TextNormalizer {
    /// NFKD without combining marks (diacritics, harakat) and tatweel; maps
    /// Arabic letters and digits to Persian/ASCII; `_`, `-` and ZWNJ become
    /// spaces; lower-cases, collapses spaces and trims.
    pub fn normalize(text: &str) -> String {
        let folded = text
            .nfkd()
            .filter(|ch| !is_combining_mark(*ch) && *ch != TATWEEL)
            .map(Self::fold)
            .flat_map(char::to_lowercase);
        Self::collapse_spaces(folded)
    }

    fn collapse_spaces(chars: impl Iterator<Item = char>) -> String {
        let mut out = String::new();
        let mut pending_space = false;
        for ch in chars {
            if ch.is_whitespace() || SEPARATOR_CHARS.contains(&ch) {
                pending_space = !out.is_empty();
                continue;
            }
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(ch);
        }
        out
    }

    fn fold(ch: char) -> char {
        match ch {
            ARABIC_YEH | ALEF_MAKSURA => PERSIAN_YEH,
            ARABIC_KAF => PERSIAN_KAF,
            ARABIC_AE => HEH,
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
