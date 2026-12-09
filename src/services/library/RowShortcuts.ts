import { ROW_MORE_SELECTOR, ROW_SELECTOR, SEARCH_INPUT_SELECTOR } from "../../constants/trackList";
import { useSelectionStore } from "../../state/useSelectionStore";
import type { LibraryShortcuts } from "../../types/shortcuts";

/** Library shortcuts (FR-006-15) acting on the row that has focus, through the DOM. */
export class RowShortcuts implements LibraryShortcuts {
  focusSearch(): void {
    document.querySelector<HTMLElement>(SEARCH_INPUT_SELECTOR)?.focus();
  }

  playFocusedRow(): void {
    this.focusedRow()?.click();
  }

  openRowMenu(): void {
    this.focusedRow()?.querySelector<HTMLElement>(ROW_MORE_SELECTOR)?.click();
  }

  dismiss(): void {
    useSelectionStore.getState().clear();
  }

  private focusedRow(): HTMLElement | null {
    return document.activeElement?.closest<HTMLElement>(ROW_SELECTOR) ?? null;
  }
}
