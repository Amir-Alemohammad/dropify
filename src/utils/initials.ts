import { EMPTY_INITIALS, INITIAL_WORD_COUNT, WORD_SEPARATORS } from "../constants/cover";

/** First letter or digit of the first two words, upper-cased; "?" when there is none. */
export function initials(label: string): string {
  const words = label
    .replace(WORD_SEPARATORS, " ")
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, INITIAL_WORD_COUNT);
  if (words.length === 0) {
    return EMPTY_INITIALS;
  }
  return words
    .map((word) => Array.from(word)[0])
    .join("")
    .toUpperCase();
}
