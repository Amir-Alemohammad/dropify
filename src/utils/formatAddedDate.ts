import { ADDED_DATE_FORMAT, ADDED_DATE_LOCALE } from "../constants/trackList";

/** The "date added" cell: "9 Dec 2026" for Unix seconds. */
export function formatAddedDate(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toLocaleDateString(ADDED_DATE_LOCALE, ADDED_DATE_FORMAT);
}
