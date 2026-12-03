import { NO_NEW_FILES_MESSAGE } from "../constants/library";
import type { ScanReport } from "../types/generated/ScanReport";

/** Toast text after a manual rescan (FR-002-11). */
export function rescanMessage(report: ScanReport): string {
  return report.added === 0 ? NO_NEW_FILES_MESSAGE : `${report.added} new files`;
}
