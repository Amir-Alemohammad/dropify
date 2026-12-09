/** What a shortcut can trigger; spec 006 adds its own names here. */
export type ShortcutActionName = "next" | "previous" | "volumeUp" | "volumeDown" | "togglePlay";

export interface ShortcutBinding {
  /** `KeyboardEvent.key` value. */
  key: string;
  ctrl: boolean;
  action: ShortcutActionName;
  /** A focused button or other control keeps this key for itself (Space clicks a button). */
  yieldsToInteractive?: boolean;
}

/** What the controller calls; the player wires these to the playback store. */
export interface ShortcutPlayer {
  togglePlay: () => void;
  next: () => void;
  previous: () => void;
  volume: () => number;
  setVolume: (volume: number) => void;
}
