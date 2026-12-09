import { SIZE_STEP as STEP, SIZE_UNITS as UNITS } from "../constants/fileSize";

/** A file size for people: 1,536 becomes "1.5 KB". */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= STEP && unit < UNITS.length - 1) {
    value /= STEP;
    unit += 1;
  }
  const text = unit === 0 ? String(value) : value.toFixed(1);
  return `${text} ${UNITS[unit]}`;
}
