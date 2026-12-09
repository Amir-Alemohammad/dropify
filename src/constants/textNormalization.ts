/** Character rules of the text normalizer (FR-006-10); mirror of the Rust constants. */
export const COMBINING_MARKS = /\p{M}/gu;
export const TATWEEL = /\u0640/g;
export const ARABIC_YEH_LIKE = /[يى]/g;
export const ARABIC_KAF = /\u0643/g;
export const ARABIC_AE = /\u06D5/g;
export const HEH = "\u0647";
export const PERSIAN_YEH = "ی";
export const PERSIAN_KAF = "ک";
export const NON_ASCII_DIGITS = /[٠-٩۰-۹]/g;
export const ARABIC_INDIC_ZERO = 0x0660;
export const PERSIAN_ZERO = 0x06f0;
export const DIGIT_COUNT = 10;
/** Word separators: ZWNJ, underscore, hyphen. */
export const SEPARATORS = /[\u200C_-]/g;
export const WHITESPACE_RUN = /\s+/g;
