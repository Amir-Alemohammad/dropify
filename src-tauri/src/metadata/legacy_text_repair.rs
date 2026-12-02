use encoding_rs::WINDOWS_1256;

const LATIN1_START: char = '\u{80}';
const LATIN1_END: char = '\u{FF}';
const ARABIC_SCRIPT: std::ops::RangeInclusive<char> = '\u{0600}'..='\u{06FF}';

/// Repairs Persian and Arabic text that older taggers stored as windows-1256
/// bytes in a field labelled Latin-1 (spec 003 FR-003-2, ruling R40).
#[derive(Debug, Clone, Copy, Default)]
pub struct LegacyTextRepair;

impl LegacyTextRepair {
    /// The windows-1256 reading when it yields Arabic-script text, else `text` unchanged.
    pub fn repair(text: &str) -> String {
        Self::as_cp1256(text)
            .filter(|repaired| repaired.chars().any(|c| ARABIC_SCRIPT.contains(&c)))
            .unwrap_or_else(|| text.to_owned())
    }

    /// Only text made of Latin-1 characters (with at least one above ASCII) can be mojibake.
    fn as_cp1256(text: &str) -> Option<String> {
        let mut has_high = false;
        let mut bytes = Vec::with_capacity(text.len());
        for c in text.chars() {
            if c > LATIN1_END {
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
}
