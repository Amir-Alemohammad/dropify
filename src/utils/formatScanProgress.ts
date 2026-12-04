import type { ScanProgress } from "../types/generated/ScanProgress";

/** "4 of 10 files" while a scan reads the folder. */
export function formatScanProgress(progress: ScanProgress): string {
  return `${progress.read} of ${progress.seen} files`;
}
