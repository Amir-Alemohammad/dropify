import type { AppErrorPayload } from "./generated/AppErrorPayload";
import type { FolderPicker } from "./library";
import type { TrackViewId } from "./view";

export interface TracksViewProps {
  view: TrackViewId;
}

export interface LoadErrorViewProps {
  error: AppErrorPayload;
}

export interface ChooseFolderViewProps {
  /** Opens the native folder dialog; a test passes its own. */
  picker?: FolderPicker;
}
