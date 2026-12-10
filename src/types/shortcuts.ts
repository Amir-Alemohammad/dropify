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
  | "dismiss"
  | "openSettings"
  | "quit";

export interface ShortcutBinding {
  /** `KeyboardEvent.key` value. */
  key: string;
  /** `KeyboardEvent.code`; when set it is matched instead of `key`, so letters work on any layout and with Caps Lock. */
  code?: string;
  ctrl: boolean;
  /** Shift must be held; when omitted it must not be. */
  shift?: boolean;
  action: ShortcutActionName;
  /** A focused control that uses this key itself keeps it (Space clicks a button; a range input does not use Space). */
  yieldsToInteractive?: boolean;
  /** A held key keeps firing; otherwise only the first press counts. */
  repeatable?: boolean;
  /** Also acts while focus is in a text field or a dialog is open (the key means nothing there). */
  anywhere?: boolean;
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
  focusSearch: () => boolean;
  /** Plays the row that has focus, as a click on it would. False when no row has focus. */
  playFocusedRow: () => boolean;
  /** Opens the ⋯ menu of the row that has focus. False when no row has focus. */
  openRowMenu: () => boolean;
  /** Esc: clears the selection. False when there was none. (The open menu closes itself.) */
  dismiss: () => boolean;
}

/** Where the shortcuts that change the open view take the user. */
export interface ShortcutNavigation {
  openSettings: () => void;
}

/** App-wide actions the shortcuts can take. */
export interface ShortcutApp {
  quit: () => void;
}
