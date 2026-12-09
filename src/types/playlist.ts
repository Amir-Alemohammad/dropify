import type { AppErrorPayload } from "./generated/AppErrorPayload";
import type { Playlist } from "./generated/Playlist";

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
