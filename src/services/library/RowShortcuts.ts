import { ROW_MORE_SELECTOR, ROW_SELECTOR, SEARCH_INPUT_SELECTOR } from "../../constants/trackList";
import { useSelectionStore } from "../../state/useSelectionStore";
import type { LibraryShortcuts } from "../../types/shortcuts";

/** Library shortcuts (FR-006-15) acting on the row that has focus, through the DOM. */
export class RowShortcuts implements LibraryShortcuts {
  focusSearch(): boolean {
    const search = document.querySelector<HTMLElement>(SEARCH_INPUT_SELECTOR);
    search?.focus();
    return search !== null;
  }

  playFocusedRow(): boolean {
    const row = this.focusedRow();
    row?.click();
    return row !== null;
  }

  openRowMenu(): boolean {
    const more = this.focusedRow()?.querySelector<HTMLElement>(ROW_MORE_SELECTOR);
    more?.click();
    return more !== undefined && more !== null;
  }

  dismiss(): boolean {
    const { selection, clear } = useSelectionStore.getState();
    clear();
    return selection.size > 0;
  }

  private focusedRow(): HTMLElement | null {
    return document.activeElement?.closest<HTMLElement>(ROW_SELECTOR) ?? null;
  }
}
