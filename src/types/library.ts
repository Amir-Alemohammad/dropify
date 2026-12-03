import type { FolderStatus } from "./generated/FolderStatus";
import type { LibraryChanged } from "./generated/LibraryChanged";
import type { ScanProgress } from "./generated/ScanProgress";
import type { ScanReport } from "./generated/ScanReport";
import type { Track } from "./generated/Track";
import type { TrackId } from "./generated/TrackId";

/** Opens the native folder picker; resolves to the chosen path, or null when the user cancels. */
export interface FolderPicker {
  pick(): Promise<string | null>;
}

export interface LibraryData {
  tracksById: Record<TrackId, Track>;
  /** Track ids in display order. */
  order: TrackId[];
  /** Null until the first status arrives. */
  folder: FolderStatus | null;
  scanning: boolean;
  progress: ScanProgress | null;
}

export interface LibraryActions {
  /** Loads folder status and tracks, then follows the core's events; resolves to the unsubscribe function. */
  start: () => Promise<() => void>;
  applyChange: (change: LibraryChanged) => void;
  rescan: () => Promise<ScanReport>;
  chooseFolder: (path: string) => Promise<void>;
}

export type LibraryState = LibraryData & LibraryActions;
