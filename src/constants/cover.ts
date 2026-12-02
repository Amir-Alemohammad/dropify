/** Cover gradient constants (same formula as docs/design/prototype.html). */
export const HASH_MULTIPLIER = 31;
export const HUE_COUNT = 360;
export const HUE_OFFSET = 40;
export const FROM_SATURATION = 55;
export const FROM_LIGHTNESS = 48;
export const TO_SATURATION = 60;
export const TO_LIGHTNESS = 32;
export const GRADIENT_ANGLE_DEG = 135;
/** Shown when a label has no letter or digit. */
export const EMPTY_INITIALS = "?";
export const INITIAL_WORD_COUNT = 2;
/** Everything except letters, digits, combining marks, ZWNJ, ZWJ and spaces separates words. */
export const WORD_SEPARATORS = /[^\p{L}\p{N}\p{M}\p{Join_Control} ]/gu;
