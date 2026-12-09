import { SECONDS_PER_HOUR, SECONDS_PER_MINUTE } from "../constants/player";

/** Total listening time for a header: "5 h 12 min", "42 min", or "30 s" under a minute. */
export function formatTotalTime(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  if (total < SECONDS_PER_MINUTE) return `${total} s`;
  const hours = Math.floor(total / SECONDS_PER_HOUR);
  const minutes = Math.floor((total % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
  return hours > 0 ? `${hours} h ${minutes} min` : `${minutes} min`;
}
