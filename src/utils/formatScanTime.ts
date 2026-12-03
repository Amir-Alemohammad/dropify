import { NEVER_SCANNED_LABEL } from "../constants/library";

/** Human text for the last scan time (Unix seconds, null before the first scan). */
export function formatScanTime(unixSeconds: number | null): string {
  if (unixSeconds === null) {
    return NEVER_SCANNED_LABEL;
  }
  return new Date(unixSeconds * 1000).toLocaleString();
}
