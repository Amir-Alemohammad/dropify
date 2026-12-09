/** What a shortcut can trigger; spec 006 adds its own names here. */
export type ShortcutActionName = "next" | "previous" | "volumeUp" | "volumeDown" | "togglePlay";

export interface ShortcutBinding {
  /** `KeyboardEvent.key` value. */
  key: string;
  ctrl: boolean;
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
