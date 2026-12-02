import { HASH_MULTIPLIER, HUE_COUNT } from "../constants/cover";

/** Stable hue (0-359) from a string; iterates code points, 32-bit unsigned like the prototype. */
export function hashHue(label: string): number {
  let hash = 0;
  for (const char of label) {
    hash = (hash * HASH_MULTIPLIER + char.charCodeAt(0)) >>> 0;
  }
  return hash % HUE_COUNT;
}
