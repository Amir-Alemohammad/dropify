use encoding_rs::WINDOWS_1256;

const LATIN1_START: char = '\u{80}';
const LATIN1_END: char = '\u{FF}';
const ARABIC_SCRIPT: [std::ops::RangeInclusive<char>; 3] = [
    '\u{0600}'..='\u{06FF}',
    '\u{FB50}'..='\u{FDFF}',
    '\u{FE70}'..='\u{FEFF}',
];
const ARABIC_YEH: char = '\u{064A}';
const PERSIAN_YEH: char = '\u{06CC}';
const ARABIC_KAF: char = '\u{0643}';
const PERSIAN_KEHEH: char = '\u{06A9}';

/// Repairs Persian and Arabic text that older taggers stored as windows-1256
/// bytes in a field labelled Latin-1 (spec 003 FR-003-2, ruling R40).
/// Strict on purpose: real Latin-1 names ("Björk") must stay untouched.
#[derive(Debug, Clone, Copy, Default)]
pub struct LegacyTextRepair;

impl LegacyTextRepair {
    /// The windows-1256 reading (with Persian yeh and keheh) when the whole
    /// value looks like mojibake, else `text` unchanged.
    pub fn repair(text: &str) -> String {
        Self::decode(text)
            .filter(|decoded| Self::is_all_arabic_script(decoded))
            .map(|decoded| Self::to_persian_letters(&decoded))
            .unwrap_or_else(|| text.to_owned())
    }

    /// Only values of Latin-1 characters with no ASCII letters can be mojibake.
    fn decode(text: &str) -> Option<String> {
        let mut has_high = false;
        let mut bytes = Vec::with_capacity(text.len());
        for c in text.chars() {
            if c > LATIN1_END || c.is_ascii_alphabetic() {
                return None;
            }
            has_high |= c >= LATIN1_START;
            bytes.push(c as u8);
        }
        has_high.then(|| {
            WINDOWS_1256
                .decode_without_bom_handling(&bytes)
                .0
                .into_owned()
        })
    }

    /// Every non-ASCII character is Arabic script, and at least one exists.
    fn is_all_arabic_script(decoded: &str) -> bool {
        let non_ascii = decoded
            .chars()
            .filter(|c| !c.is_ascii() && !c.is_whitespace());
        let mut found = false;
        for c in non_ascii {
            if !ARABIC_SCRIPT.iter().any(|range| range.contains(&c)) {
                return false;
            }
            found = true;
        }
        found
    }

    fn to_persian_letters(decoded: &str) -> String {
        decoded
            .chars()
            .map(|c| match c {
                ARABIC_YEH => PERSIAN_YEH,
                ARABIC_KAF => PERSIAN_KEHEH,
                other => other,
            })
            .collect()
    }
}
