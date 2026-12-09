import { SECONDS_PER_HOUR, SECONDS_PER_MINUTE } from "../constants/player";

const twoDigits = (value: number): string => String(value).padStart(2, "0");

/** Player clock text for a time in ms: "1:23", or "1:02:03" from one hour up. Fractions of a second are dropped. */
export function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const hours = Math.floor(total / SECONDS_PER_HOUR);
  const minutes = Math.floor((total % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
  const seconds = total % SECONDS_PER_MINUTE;
  return hours > 0
    ? `${hours}:${twoDigits(minutes)}:${twoDigits(seconds)}`
    : `${minutes}:${twoDigits(seconds)}`;
}
