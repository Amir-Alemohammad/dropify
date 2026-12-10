import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import type { Track } from "../../types/generated/Track";
import { Sidebar } from "../Sidebar";

const track = (id: number, patch: Partial<Track> = {}) =>
  ({ id, needs_tags: false, liked: false, artist: null, first_seen_at: 0, ...patch }) as Track;

function loadLibrary(tracks: Track[]) {
  useLibraryStore.setState({
    tracksById: Object.fromEntries(tracks.map((t) => [t.id, t])),
    order: tracks.map((t) => t.id),
  });
}

const navButton = (name: string) => screen.getByRole("button", { name: new RegExp(name) });

describe("Sidebar needs-tags count", () => {
  beforeEach(() => loadLibrary([]));
  afterEach(cleanup);

  it("shows the count of tracks needing tags in the warning color", () => {
    loadLibrary([track(1, { needs_tags: true }), track(2, { needs_tags: true }), track(3)]);
    render(<Sidebar />);

    expect(document.querySelector(".nav-count-warn")?.textContent).toBe("2");
  });

  it("shows no warning color when every track has tags", () => {
    loadLibrary([track(1)]);
    render(<Sidebar />);

    expect(document.querySelector(".nav-count-warn")).toBeNull();
  });
});

describe("Sidebar views", () => {
  beforeEach(() => {
    loadLibrary([
      track(1, { artist: "Example", liked: true }),
      track(2, { artist: "Example" }),
      track(3, { artist: "Hichkas", needs_tags: true }),
    ]);
    useUiStore.setState({ view: "all", artist: null, query: "" });
  });
  afterEach(cleanup);

  it("shows a count beside every view", () => {
    render(<Sidebar />);

    expect(navButton("All tracks").textContent).toContain("3");
    expect(navButton("Artists").textContent).toContain("2");
    expect(navButton("Liked").textContent).toContain("1");
    expect(navButton("Needs tags").textContent).toContain("1");
    expect(navButton("Recently added").textContent).toContain("0");
  });

  it("marks the open view with aria-current page", () => {
    render(<Sidebar />);

    expect(navButton("All tracks").getAttribute("aria-current")).toBe("page");
    expect(navButton("Liked").getAttribute("aria-current")).toBeNull();
  });

  it("switches the view when an item is clicked", () => {
    render(<Sidebar />);

    fireEvent.click(navButton("Needs tags"));

    expect(useUiStore.getState().view).toBe("needsTags");
    expect(navButton("Needs tags").getAttribute("aria-current")).toBe("page");
    expect(navButton("All tracks").getAttribute("aria-current")).toBeNull();
  });

  it("keeps Artists marked while one artist is open", () => {
    useUiStore.setState({ view: "artist", artist: "Example" });
    render(<Sidebar />);

    expect(navButton("Artists").getAttribute("aria-current")).toBe("page");
  });
});

describe("Sidebar settings button", () => {
  beforeEach(() => useUiStore.setState({ view: "all", artist: null, query: "" }));
  afterEach(cleanup);

  it("opens the settings view and marks it as the current page", () => {
    render(<Sidebar />);

    const gear = screen.getByRole("button", { name: "Settings" });
    expect(gear.getAttribute("aria-current")).toBeNull();
    fireEvent.click(gear);

    expect(useUiStore.getState().view).toBe("settings");
    expect(screen.getByRole("button", { name: "Settings" }).getAttribute("aria-current")).toBe(
      "page",
    );
  });
});
