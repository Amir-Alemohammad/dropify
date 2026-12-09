import type { AppErrorPayload } from "./generated/AppErrorPayload";
import type { Playlist } from "./generated/Playlist";
import type { TrackId } from "./generated/TrackId";
import type { MenuOrigin } from "./menu";

export interface PlaylistData {
  /** Every playlist in sidebar order, present tracks only. */
  playlists: Playlist[];
  /** Why the playlists could not be loaded at start; null otherwise. */
  loadError: AppErrorPayload | null;
}

export interface PlaylistActions {
  /** Loads the playlists, then follows the core's events; resolves to the unsubscribe function. */
  start: () => Promise<() => void>;
}

export type PlaylistStoreState = PlaylistData & PlaylistActions;

export interface NewPlaylistInputProps {
  /** Called with the playlist once the core has created it. */
  onCreated: (playlist: Playlist) => void | Promise<void>;
  onCancel: () => void;
}

export interface ConfirmInlineProps {
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/** What the Add to playlist picker is showing. */
export type PickerStage =
  { kind: "pick" } | { kind: "confirm"; playlist: Playlist } | { kind: "name" };

export interface PlaylistPickerMenuProps {
  ids: TrackId[];
  origin: MenuOrigin;
  onClose: () => void;
}
