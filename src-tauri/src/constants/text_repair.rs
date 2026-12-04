//! Character rules for repairing and rejecting badly decoded tag text.

use std::ops::RangeInclusive;

/// First and last character of the Latin-1 upper half, where windows-1256 bytes land when a
/// tagger labels them Latin-1.
pub const LATIN1_START: char = '\u{80}';
pub const LATIN1_END: char = '\u{FF}';
/// Arabic-script blocks: Arabic, Presentation Forms-A, Presentation Forms-B.
pub const ARABIC_SCRIPT: [RangeInclusive<char>; 3] = [
    '\u{0600}'..='\u{06FF}',
    '\u{FB50}'..='\u{FDFF}',
    '\u{FE70}'..='\u{FEFF}',
];
/// Replacement character that lossy text decoding leaves behind.
pub const REPLACEMENT_CHAR: char = '\u{FFFD}';
