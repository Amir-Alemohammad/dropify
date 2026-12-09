import {
  ARABIC_AE,
  ARABIC_KAF,
  ARABIC_YEH_LIKE,
  COMBINING_MARKS,
  DIGIT_COUNT,
  HEH,
  NON_ASCII_DIGITS,
  PERSIAN_KAF,
  PERSIAN_YEH,
  PERSIAN_ZERO,
  ARABIC_INDIC_ZERO,
  SEPARATORS,
  TATWEEL,
  WHITESPACE_RUN,
} from "../../constants/textNormalization";

/**
 * Folds text so spelling variants compare equal (FR-006-10). Twin of the Rust
 * `TextNormalizer`; both are tested against docs/design/normalization-cases.json.
 */
export class TextNormalizer {
  static normalize(text: string): string {
    const folded = text
      .normalize("NFKD")
      .replace(COMBINING_MARKS, "")
      .replace(TATWEEL, "")
      .replace(ARABIC_YEH_LIKE, PERSIAN_YEH)
      .replace(ARABIC_KAF, PERSIAN_KAF)
      .replace(ARABIC_AE, HEH)
      .replace(NON_ASCII_DIGITS, TextNormalizer.toAsciiDigit)
      .replace(SEPARATORS, " ")
      .toLowerCase();
    return folded.replace(WHITESPACE_RUN, " ").trim();
  }

  private static toAsciiDigit(digit: string): string {
    const code = digit.charCodeAt(0);
    const zero = code >= PERSIAN_ZERO ? PERSIAN_ZERO : ARABIC_INDIC_ZERO;
    return String((code - zero) % DIGIT_COUNT);
  }
}
