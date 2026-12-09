import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { TRACK_LIST_LABELS, VIEW_HEADER_LABELS } from "../../constants/labels";
import { useUiStore } from "../../state/useUiStore";
import { SortSelect } from "../SortSelect";
import { TrackListHead } from "../TrackListHead";

const header = (name: string) => screen.getByRole("columnheader", { name });

describe("TrackListHead (FR-006-8, R85)", () => {
  beforeEach(() => useUiStore.setState({ view: "all", artist: null, sorts: {} }));
  afterEach(cleanup);

  it("has a sort button for title, artist, added and time", () => {
    render(<TrackListHead />);

    for (const label of ["title", "artist", "added", "duration"] as const) {
      expect(screen.getByRole("button", { name: TRACK_LIST_LABELS[label] })).toBeTruthy();
    }
  });

  it("marks the active sort with aria-sort and the others none", () => {
    render(<TrackListHead />);

    expect(header(TRACK_LIST_LABELS.added).getAttribute("aria-sort")).toBe("descending");
    expect(header(TRACK_LIST_LABELS.title).getAttribute("aria-sort")).toBe("none");

    useUiStore.getState().setSort("all", "title");
    // re-render through the store
    cleanup();
    render(<TrackListHead />);
    expect(header(TRACK_LIST_LABELS.title).getAttribute("aria-sort")).toBe("ascending");
    expect(header(TRACK_LIST_LABELS.added).getAttribute("aria-sort")).toBe("none");
  });

  it.each([
    ["title", "title"],
    ["artist", "artist"],
    ["added", "added"],
    ["duration", "duration"],
  ] as const)("clicking %s sets the view's sort to %s", (label, sort) => {
    useUiStore.setState({ sorts: { all: sort === "added" ? "title" : "added" } });
    render(<TrackListHead />);

    fireEvent.click(screen.getByRole("button", { name: TRACK_LIST_LABELS[label] }));

    expect(useUiStore.getState().sorts.all).toBe(sort);
  });

  it("sorts the artist view under its own key", () => {
    useUiStore.setState({ view: "artist", artist: "Zed" });
    render(<TrackListHead />);

    fireEvent.click(screen.getByRole("button", { name: TRACK_LIST_LABELS.title }));

    expect(useUiStore.getState().sorts.artist).toBe("title");
    expect(useUiStore.getState().sorts.all).toBeUndefined();
  });

  it("stays in step with the sort menu in both directions", () => {
    render(
      <>
        <SortSelect route="all" />
        <TrackListHead />
      </>,
    );

    fireEvent.click(screen.getByRole("button", { name: TRACK_LIST_LABELS.duration }));
    const select = screen.getByRole("combobox", { name: VIEW_HEADER_LABELS.sort });
    expect((select as HTMLSelectElement).value).toBe("duration");

    fireEvent.change(select, { target: { value: "artist" } });
    expect(header(TRACK_LIST_LABELS.artist).getAttribute("aria-sort")).toBe("ascending");
    expect(header(TRACK_LIST_LABELS.duration).getAttribute("aria-sort")).toBe("none");
  });

  it("is operable from the keyboard: the headers are real buttons in the tab order", () => {
    render(<TrackListHead />);

    const button = screen.getByRole("button", { name: TRACK_LIST_LABELS.artist });
    expect(button.tagName).toBe("BUTTON");
    expect(button.getAttribute("tabindex")).not.toBe("-1");
    button.focus();
    expect(document.activeElement).toBe(button);
  });

  it("is not hidden from assistive technology", () => {
    const { container } = render(<TrackListHead />);

    expect(container.querySelector('.th[aria-hidden="true"]')).toBeNull();
  });
});
