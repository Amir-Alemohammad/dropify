import { SEARCH_INPUT_SELECTOR, TABBABLE_ROW_SELECTOR } from "../constants/trackList";

/** Where focus goes when a dialog closes: its opener, else the list's tabbable row, else the search box. */
export class FocusReturn {
  static to(opener: HTMLElement | null): void {
    FocusReturn.target(opener)?.focus();
  }

  private static target(opener: HTMLElement | null): HTMLElement | null {
    if (opener?.isConnected) {
      return opener;
    }
    return (
      document.querySelector<HTMLElement>(TABBABLE_ROW_SELECTOR) ??
      document.querySelector<HTMLElement>(SEARCH_INPUT_SELECTOR)
    );
  }
}
