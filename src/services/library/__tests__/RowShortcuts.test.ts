import { afterEach, describe, expect, it, vi } from "vitest";

import { useSelectionStore } from "../../../state/useSelectionStore";
import { RowShortcuts } from "../RowShortcuts";
import { Selection } from "../Selection";

function mount(html: string) {
  document.body.innerHTML = html;
}

describe("RowShortcuts", () => {
  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("focuses the search box", () => {
    mount('<input type="search" />');

    new RowShortcuts().focusSearch();

    expect(document.activeElement).toBe(document.querySelector("input"));
  });

  it("clicks the focused row to play it", () => {
    mount('<div role="option" tabindex="0" id="row"><span class="more"></span></div>');
    const row = document.getElementById("row") as HTMLElement;
    const clicked = vi.fn();
    row.addEventListener("click", clicked);
    row.focus();

    new RowShortcuts().playFocusedRow();

    expect(clicked).toHaveBeenCalledTimes(1);
  });

  it("does nothing when focus is not on a row", () => {
    mount('<div role="option" id="row"></div><button id="other"></button>');
    const clicked = vi.fn();
    document.getElementById("row")?.addEventListener("click", clicked);
    document.getElementById("other")?.focus();

    new RowShortcuts().playFocusedRow();

    expect(clicked).not.toHaveBeenCalled();
  });

  it("opens the menu through the focused row's more button", () => {
    mount('<div role="option" tabindex="0" id="row"><button class="more"></button></div>');
    const clicked = vi.fn();
    document.querySelector(".more")?.addEventListener("click", clicked);
    (document.getElementById("row") as HTMLElement).focus();

    new RowShortcuts().openRowMenu();

    expect(clicked).toHaveBeenCalledTimes(1);
  });

  it("dismisses by clearing the selection", () => {
    useSelectionStore.setState({
      selection: Selection.empty().apply([1], 1, { toggle: false, range: false }),
    });

    new RowShortcuts().dismiss();

    expect(useSelectionStore.getState().selection.size).toBe(0);
  });

  it("reports whether it acted", () => {
    mount('<button id="other"></button>');
    document.getElementById("other")?.focus();
    const shortcuts = new RowShortcuts();

    expect(shortcuts.focusSearch()).toBe(false);
    expect(shortcuts.playFocusedRow()).toBe(false);
    expect(shortcuts.openRowMenu()).toBe(false);
    expect(shortcuts.dismiss()).toBe(false);
  });
});
