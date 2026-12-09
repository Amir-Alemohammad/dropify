//! Character rules of the text normalizer (Persian-aware).

pub const ARABIC_YEH: char = '\u{064A}';
pub const PERSIAN_YEH: char = '\u{06CC}';
pub const ARABIC_KAF: char = '\u{0643}';
pub const PERSIAN_KAF: char = '\u{06A9}';
pub const ZWNJ: char = '\u{200C}';
pub const TATWEEL: char = '\u{0640}';
/// Letter AE, what ۀ decomposes to under NFKD (R83).
pub const ARABIC_AE: char = '\u{06D5}';
pub const HEH: char = '\u{0647}';
pub const ALEF_MAKSURA: char = '\u{0649}';
pub const ARABIC_INDIC_ZERO: u32 = 0x0660;
pub const PERSIAN_ZERO: u32 = 0x06F0;
pub const DIGIT_COUNT: u32 = 10;
/// Characters that act as word separators.
pub const SEPARATOR_CHARS: [char; 3] = ['_', '-', ZWNJ];
