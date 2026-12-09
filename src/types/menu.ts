import type { ReactNode } from "react";

import type { TrackId } from "./generated/TrackId";

export interface MenuItem {
  id: string;
  label: string;
  /** Shown but cannot be chosen; `tooltip` says why. */
  disabled?: boolean;
  tooltip?: string;
  /** A divider is drawn above this item. */
  separatorBefore?: boolean;
  /** Choosing it leaves the menu open, because its action opens a follow-up in the same place. */
  keepOpen?: boolean;
  onSelect: () => void;
}

/** Where a menu opens: a point in the window, and the control that gets focus back when it closes. */
export interface MenuOrigin {
  x: number;
  y: number;
  opener: HTMLElement | null;
}

export interface ContextMenuProps {
  label: string;
  /** The menu's items; leave out when giving `children`. */
  items?: readonly MenuItem[];
  /** Replaces the items with other content (a question or a field); focus and Tab are then its own. */
  children?: ReactNode;
  origin: MenuOrigin;
  onClose: () => void;
}

export interface BoxSize {
  width: number;
  height: number;
}

export interface MenuPosition {
  left: number;
  top: number;
}

/** What the track menu asks for; the host does the work. */
export interface TrackMenuHandlers {
  playNext: (ids: TrackId[]) => void;
  enqueue: (ids: TrackId[]) => void;
  edit: (id: TrackId) => void;
  showInFolder: (id: TrackId) => void;
  properties: (id: TrackId) => void;
  openArtist: (artist: string) => void;
  toggleLike: (id: TrackId) => void;
  /** Opens the playlist picker in place of the menu. */
  addToPlaylist: () => void;
  /** Removes the tracks at these indexes (among the playlist's present tracks) from the playlist. */
  removeFromPlaylist: (playlistId: number, indexes: number[]) => void;
}

/** The playlist the open view shows, with its present tracks in order. */
export interface OpenPlaylist {
  id: number;
  trackIds: readonly TrackId[];
  /** Which copy of its track the menu was opened on (0 for the first); tells duplicates apart. */
  anchorOccurrence: number;
}

/** An open track menu: the tracks it acts on, in visible order, and where it is. */
export interface TrackMenuRequest {
  /** The track the menu was opened on (its ⋯ button shows aria-expanded). */
  anchorId: TrackId;
  /** The anchor track's artist, if it has one; Go to artist opens it. */
  anchorArtist: string | null;
  /** Which copy of the anchor track the menu was opened on (0 for the first). */
  anchorOccurrence: number;
  ids: TrackId[];
  origin: MenuOrigin;
}

export interface TrackMenuHostProps {
  menu: TrackMenuRequest | null;
  onClose: () => void;
}

/** The dialog opened from the menu, if any. */
export interface MenuDialog {
  kind: "edit" | "properties";
  id: TrackId;
}

/** The open track dialog, and how to open or close it. */
export interface TrackDialogState {
  dialog: MenuDialog | null;
  openEdit: (id: TrackId) => void;
  openProperties: (id: TrackId) => void;
  close: () => void;
}
