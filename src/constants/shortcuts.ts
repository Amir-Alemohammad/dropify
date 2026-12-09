import type { ShortcutBinding } from "../types/shortcuts";

/** Volume moves by this much per wheel notch or Ctrl+Up/Down (FR-008-4). */
export const VOLUME_STEP = 5;

export const VOLUME_MIN = 0;
export const VOLUME_MAX = 100;

/** The key map; spec 006 appends its bindings. */
export const SHORTCUT_BINDINGS: readonly ShortcutBinding[] = [
  { key: "ArrowRight", ctrl: true, action: "next" },
  { key: "ArrowLeft", ctrl: true, action: "previous" },
  { key: "ArrowUp", ctrl: true, action: "volumeUp" },
  { key: "ArrowDown", ctrl: true, action: "volumeDown" },
  { key: " ", ctrl: false, action: "togglePlay", yieldsToInteractive: true },
];
