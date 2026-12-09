const TEXT_INPUT_TYPES = new Set(["text", "search", "email", "url", "tel", "password", "number"]);
const SPACE_USING_SELECTOR = "button, a[href], select, summary, textarea, [role='button']";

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
