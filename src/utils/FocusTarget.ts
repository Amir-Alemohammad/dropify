import { OPEN_MODAL_SELECTOR } from "../constants/trackList";
import { SPACE_USING_SELECTOR, TEXT_INPUT_TYPES } from "../constants/shortcuts";

/** Answers what kind of control an event came from. */
export class FocusTarget {
  static isTextField(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) {
      return false;
    }
    if (target.isContentEditable || target instanceof HTMLTextAreaElement) {
      return true;
    }
    return target instanceof HTMLInputElement && TEXT_INPUT_TYPES.has(target.type);
  }

  /** A modal dialog is open; shortcuts stay out of its way. */
  static modalIsOpen(): boolean {
    return document.querySelector(OPEN_MODAL_SELECTOR) !== null;
  }

  /** Controls where Space has its own meaning; sliders and range inputs are not among them. */
  static keepsSpace(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) {
      return false;
    }
    if (target instanceof HTMLInputElement) {
      return target.type !== "range";
    }
    return target.isContentEditable || target.matches(SPACE_USING_SELECTOR);
  }
}
