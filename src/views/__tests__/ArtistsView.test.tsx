import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { act } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { SCROLL_SETTLE_MS } from "../../constants/uiPrefs";
import { VIEW_HEADER_LABELS } from "../../constants/labels";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import type { Track } from "../../types/generated/Track";
import { ArtistsView } from "../ArtistsView";
import { TracksView } from "../TracksView";

function loadLibrary(tracks: Track[]) {
  useLibraryStore.setState({
    tracksById: Object.fromEntries(tracks.map((track) => [track.id, track])),
    order: tracks.map((track) => track.id),
  });
}

describe("ArtistsView", () => {
  beforeEach(() => {
    useUiStore.setState({ view: "artists", artist: null, query: "", sorts: {} });
    loadLibrary([
      makeTrack(1, { artist: "Hichkas", title: "One" }),
      makeTrack(2, { artist: "Example", title: "Two" }),
      makeTrack(3, { artist: "Example", title: "Three" }),
      makeTrack(4, { artist: "Example", title: "Four" }),
      makeTrack(5, { artist: null, title: "Five" }),
      makeTrack(6, { artist: "Ahmad", title: "Six" }),
    ]);
  });
  afterEach(cleanup);

  it("shows one card per grouped artist, most tracks first then by name", () => {
    render(<ArtistsView />);

    const cards = screen.getAllByRole("button").filter((b) => b.classList.contains("artist"));
    expect(cards.map((card) => card.textContent)).toEqual([
      expect.stringContaining("Example"),
      expect.stringContaining("Ahmad"),
      expect.stringContaining("Hichkas"),
    ]);
    expect(cards[0].textContent).toContain(VIEW_HEADER_LABELS.trackCount(3));
  });

  it("counts the artists and the tracks without one in the header", () => {
    render(<ArtistsView />);

    expect(screen.getByText("3 artists · 1 track without an artist")).toBeTruthy();
  });

  it("filters the cards by the search text", () => {
    useUiStore.setState({ query: "hich" });
    render(<ArtistsView />);

    expect(screen.getByText("Hichkas")).toBeTruthy();
    expect(screen.queryByText("Ahmad")).toBeNull();
  });

  it("opens the Artist view with the tracks of every spelling", () => {
    render(<ArtistsView />);

    fireEvent.click(screen.getByRole("button", { name: /Example/ }));

    const { view, artist } = useUiStore.getState();
    expect([view, artist]).toEqual(["artist", "Example"]);
    cleanup();
    render(<TracksView view="artist" />);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Example");
    for (const title of ["Two", "Three", "Four"]) {
      expect(screen.getByText(title)).toBeTruthy();
    }
    expect(screen.queryByText("One")).toBeNull();
  });

  describe("scroll memory for a grid that appears later (M5)", () => {
    beforeEach(() => {
      vi.useFakeTimers();
      useUiStore.setState({ prefsLoaded: true, scrolls: {} });
      useLibraryStore.setState({ folder: { path: "/music" } as never });
    });
    afterEach(() => vi.useRealTimers());

    const grid = () => document.querySelector(".list-wrap") as HTMLElement;
    const scrollTo = (top: number) => {
      grid().scrollTop = top;
      fireEvent.scroll(grid());
      vi.advanceTimersByTime(SCROLL_SETTLE_MS);
    };

    it("remembers the scroll of a grid that was first drawn after a search emptied it", () => {
      useUiStore.setState({ query: "zzz" });
      render(<ArtistsView />);
      expect(document.querySelector(".list-wrap")).toBeNull();

      act(() => useUiStore.setState({ query: "" }));
      scrollTo(240);

      expect(useUiStore.getState().scrolls.artists).toBe(240);
    });

    it("puts a saved position back on a grid that appears after the library arrives", () => {
      useUiStore.setState({ scrolls: { artists: 180 } });
      loadLibrary([]);
      render(<ArtistsView />);

      act(() => loadLibrary([makeTrack(1, { artist: "Hichkas" })]));

      expect(grid().scrollTop).toBe(180);
    });
  });
});
