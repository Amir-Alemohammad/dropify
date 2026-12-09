import type { ClickModifiers } from "../../types/selection";

/** Reads which selection change a click asks for: Ctrl or Cmd toggles, Shift extends. */
export class ClickModifierReader {
  static from(event: { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }): ClickModifiers {
    return { toggle: event.ctrlKey || event.metaKey, range: event.shiftKey };
  }
}
