const TEXT_INPUT_TYPES = new Set(["text", "search", "email", "url", "tel", "password", "number"]);
const INTERACTIVE_SELECTOR = "button, a[href], select, summary, [role='button'], [role='slider']";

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

  static isInteractive(target: EventTarget | null): boolean {
    return (
      target instanceof HTMLElement &&
      (target.matches(INTERACTIVE_SELECTOR) || target instanceof HTMLInputElement)
    );
  }
}
