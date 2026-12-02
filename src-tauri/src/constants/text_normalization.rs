//! Character rules of the text normalizer (Persian-aware).

use std::ops::RangeInclusive;

pub const ARABIC_YEH: char = '\u{064A}';
pub const PERSIAN_YEH: char = '\u{06CC}';
pub const ARABIC_KAF: char = '\u{0643}';
pub const PERSIAN_KAF: char = '\u{06A9}';
pub const ZWNJ: char = '\u{200C}';
pub const TATWEEL: char = '\u{0640}';
/// Harakat (fathatan to sukun).
pub const HARAKAT: RangeInclusive<char> = '\u{064B}'..='\u{0652}';
pub const SUPERSCRIPT_ALEF: char = '\u{0670}';
pub const ARABIC_INDIC_ZERO: u32 = 0x0660;
pub const PERSIAN_ZERO: u32 = 0x06F0;
pub const DIGIT_COUNT: u32 = 10;
/// Characters that act as word separators.
pub const SEPARATOR_CHARS: [char; 3] = ['_', '-', ZWNJ];
