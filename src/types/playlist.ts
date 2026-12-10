import type { RefObject } from "react";

import type { AppErrorPayload } from "./generated/AppErrorPayload";
import type { PlayContext } from "./generated/PlayContext";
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

/** Where focus goes once the order a move produced has been drawn. */
export interface PendingFocus {
  index: number;
  /** False when focus was elsewhere (a pointer drag): the row only becomes the tab stop. */
  takeFocus: boolean;
}

export interface PlaylistReorderOptions {
  playlistId: number;
  /** The shown rows' track ids; a new array means a new order arrived. */
  order: readonly TrackId[];
  listRef: RefObject<HTMLElement | null>;
  /** Makes the row at an index the tab stop, and gives it focus when asked. */
  activate: (index: number, takeFocus: boolean) => void;
}

export interface PlaylistHeaderActionsProps {
  playlist: Playlist;
  /** What Play and Shuffle start: the playlist's tracks in its own order. */
  context: PlayContext;
}

/** What the playlist header's action area is showing. */
export type HeaderMode = "idle" | "rename" | "delete";

export interface PlaylistNameFieldProps {
  /** The text the field starts with. */
  initialName?: string;
  /** Label of the button that saves the name. */
  submitLabel: string;
  /** Saves the cleaned name; a refusal throws and shows under the field. */
  onSubmit: (name: string) => Promise<void>;
  onCancel: () => void;
}
