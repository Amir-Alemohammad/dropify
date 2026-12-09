/** What a shortcut can trigger. */
export type ShortcutActionName =
  | "next"
  | "previous"
  | "volumeUp"
  | "volumeDown"
  | "togglePlay"
  | "focusSearch"
  | "playFocusedRow"
  | "openRowMenu"
  | "dismiss";

export interface ShortcutBinding {
  /** `KeyboardEvent.key` value. */
  key: string;
  ctrl: boolean;
  /** Shift must be held; when omitted it must not be. */
  shift?: boolean;
  action: ShortcutActionName;
  /** A focused control that uses this key itself keeps it (Space clicks a button; a range input does not use Space). */
  yieldsToInteractive?: boolean;
  /** A held key keeps firing; otherwise only the first press counts. */
  repeatable?: boolean;
}

/** What the controller calls; the player wires these to the playback store. */
export interface ShortcutPlayer {
  togglePlay: () => void;
  next: () => void;
  previous: () => void;
  volume: () => number;
  setVolume: (volume: number) => void;
}

/** The library list's side of the shortcuts (FR-006-15); the list wires these to its rows. */
export interface LibraryShortcuts {
  focusSearch: () => void;
  /** Plays the row that has focus, as a click on it would. */
  playFocusedRow: () => void;
  /** Opens the ⋯ menu of the row that has focus. */
  openRowMenu: () => void;
  /** Esc: closes menus and clears the selection. */
  dismiss: () => void;
}
