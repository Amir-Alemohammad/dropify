import type { ShortcutBinding } from "../types/shortcuts";

/** The key map. Held keys repeat only where `repeatable` is set. */
export const SHORTCUT_BINDINGS: readonly ShortcutBinding[] = [
  { key: "ArrowRight", ctrl: true, action: "next" },
  { key: "ArrowLeft", ctrl: true, action: "previous" },
  { key: "ArrowUp", ctrl: true, action: "volumeUp", repeatable: true },
  { key: "ArrowDown", ctrl: true, action: "volumeDown", repeatable: true },
  { key: " ", ctrl: false, action: "togglePlay", yieldsToInteractive: true },
  { key: "f", code: "KeyF", ctrl: true, action: "focusSearch" },
  { key: "Enter", ctrl: false, action: "playFocusedRow", yieldsToInteractive: true },
  { key: "F10", ctrl: false, shift: true, action: "openRowMenu" },
  { key: "ContextMenu", ctrl: false, action: "openRowMenu" },
  { key: "Escape", ctrl: false, action: "dismiss" },
  // By physical key, so it works on the Persian layout too.
  { key: ",", code: "Comma", ctrl: true, action: "openSettings" },
  { key: "q", code: "KeyQ", ctrl: true, action: "quit", anywhere: true },
];

/** Input types that take typed text, so shortcuts stay out of the way. */
export const TEXT_INPUT_TYPES: ReadonlySet<string> = new Set([
  "text",
  "search",
  "email",
  "url",
  "tel",
  "password",
  "number",
]);

/** Controls where Space already has its own meaning. */
export const SPACE_USING_SELECTOR = "button, a[href], select, summary, textarea, [role='button']";

/** A real modal dialog (the ModalDialog shell). The overlay queue drawer also sets aria-modal but is not one. */
export const OPEN_MODAL_SELECTOR = '.dialog[aria-modal="true"]';
