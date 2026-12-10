import {
  FOLDER_STATUS,
  LIBRARY_CHANGED,
  LIBRARY_NEW_TRACKS,
  LIBRARY_SCAN_FINISHED,
  LIBRARY_SCAN_PROGRESS,
} from "../constants/events";
import type { FolderStatus } from "../types/generated/FolderStatus";
import type { LibraryChanged } from "../types/generated/LibraryChanged";
import type { NewTracks } from "../types/generated/NewTracks";
import type { ScanProgress } from "../types/generated/ScanProgress";
import type { ScanReport } from "../types/generated/ScanReport";
import type { TrackId } from "../types/generated/TrackId";
import type { Track } from "../types/generated/Track";
import { TauriBridge } from "./TauriBridge";

/** Commands and events of the library core. */
export class LibraryService {
  static listTracks(): Promise<Track[]> {
    return TauriBridge.invoke<Track[]>("list_tracks");
  }

  static folderStatus(): Promise<FolderStatus> {
    return TauriBridge.invoke<FolderStatus>("get_folder_status");
  }

  static rescan(): Promise<ScanReport> {
    return TauriBridge.invoke<ScanReport>("rescan");
  }

  static chooseFolder(path: string): Promise<FolderStatus> {
    return TauriBridge.invoke<FolderStatus>("choose_folder", { path });
  }

  /** Opens the file manager with the track's file selected. The core resolves the path. */
  static showInFolder(id: TrackId): Promise<void> {
    return TauriBridge.invoke<void>("show_in_folder", { id });
  }

  static onChanged(handler: (change: LibraryChanged) => void): Promise<() => void> {
    return TauriBridge.listen<LibraryChanged>(LIBRARY_CHANGED, handler);
  }

  /** Downloads that finished close together, once per group (FR-004-6). They also arrive by `library:changed`. */
  static onNewTracks(handler: (group: NewTracks) => void): Promise<() => void> {
    return TauriBridge.listen<NewTracks>(LIBRARY_NEW_TRACKS, handler);
  }

  static onScanProgress(handler: (progress: ScanProgress) => void): Promise<() => void> {
    return TauriBridge.listen<ScanProgress>(LIBRARY_SCAN_PROGRESS, handler);
  }

  /** Always fires when a scan ends, even when nothing changed. */
  static onScanFinished(handler: (report: ScanReport) => void): Promise<() => void> {
    return TauriBridge.listen<ScanReport>(LIBRARY_SCAN_FINISHED, handler);
  }

  static onFolderStatus(handler: (status: FolderStatus) => void): Promise<() => void> {
    return TauriBridge.listen<FolderStatus>(FOLDER_STATUS, handler);
  }
}
