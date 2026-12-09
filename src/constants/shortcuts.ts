import type { ShortcutBinding } from "../types/shortcuts";

/** The key map; spec 006 appends its bindings. Held keys repeat only where `repeatable` is set. */
export const SHORTCUT_BINDINGS: readonly ShortcutBinding[] = [
  { key: "ArrowRight", ctrl: true, action: "next" },
  { key: "ArrowLeft", ctrl: true, action: "previous" },
  { key: "ArrowUp", ctrl: true, action: "volumeUp", repeatable: true },
  { key: "ArrowDown", ctrl: true, action: "volumeDown", repeatable: true },
  { key: " ", ctrl: false, action: "togglePlay", yieldsToInteractive: true },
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
