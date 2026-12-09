import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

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
});
