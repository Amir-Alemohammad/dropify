import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: {
    playContext: vi.fn(),
    togglePlay: vi.fn(),
    setShuffle: vi.fn(),
  },
}));

import { PLAIN_CLICK } from "../../constants/selection";
import { EMPTY_LABELS, VIEW_LABELS } from "../../constants/labels";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { PlayerService } from "../../services/PlayerService";
import { usePlaylistStore } from "../../state/usePlaylistStore";
import { useLibraryStore } from "../../state/useLibraryStore";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useSelectionStore } from "../../state/useSelectionStore";
import { useUiStore } from "../../state/useUiStore";
import type { Track } from "../../types/generated/Track";
import { TracksView } from "../TracksView";

const service = vi.mocked(PlayerService);

function loadLibrary(tracks: Track[]) {
  useLibraryStore.setState({
    tracksById: Object.fromEntries(tracks.map((track) => [track.id, track])),
    order: tracks.map((track) => track.id),
  });
}

describe("TracksView", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    service.playContext.mockResolvedValue(IDLE_PLAYER_STATE);
    service.setShuffle.mockResolvedValue(IDLE_PLAYER_STATE);
    service.togglePlay.mockResolvedValue(IDLE_PLAYER_STATE);
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE });
    useUiStore.setState({ view: "all", artist: null, query: "", sorts: {} });
    loadLibrary([
      makeTrack(1, { title: "Bravo", artist: "Zed", first_seen_at: 100 }),
      makeTrack(2, { title: "Alpha", artist: "Yan", first_seen_at: 300 }),
      makeTrack(3, { title: "Charlie", artist: "Xi", first_seen_at: 200, duration_ms: 60_000 }),
    ]);
  });
  afterEach(cleanup);

  it("shows the label, title and the track count with total time", () => {
    render(<TracksView view="all" />);

    expect(screen.getByText(VIEW_LABELS.all.eyebrow)).toBeTruthy();
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(VIEW_LABELS.all.title);
    expect(screen.getByText("3 tracks · 1 min")).toBeTruthy();
  });

  it("plays the clicked row with the visible ids in visible order", () => {
    useUiStore.setState({ sorts: { all: "title" } });
    render(<TracksView view="all" />);

    fireEvent.click(screen.getByText("Charlie"));

    const [context, start] = service.playContext.mock.calls[0];
    expect(context.track_ids).toEqual([2, 1, 3]);
    expect(context.kind).toBe("All");
    expect(start).toBe(3);
  });

  it("opens the Liked view on the most recently liked track and lists only liked tracks", () => {
    loadLibrary([
      makeTrack(1, { title: "Bravo", liked: true, liked_at: 10 }),
      makeTrack(2, { title: "Alpha", liked: false }),
      makeTrack(3, { title: "Charlie", liked: true, liked_at: 20 }),
    ]);
    render(<TracksView view="liked" />);

    fireEvent.click(screen.getByText("Bravo"));

    expect(service.playContext.mock.calls[0][0].track_ids).toEqual([3, 1]);
  });

  it("freezes the searched list into the context", () => {
    useUiStore.setState({ query: "l" });
    render(<TracksView view="all" />);

    fireEvent.click(screen.getByText("Charlie"));

    const [context] = service.playContext.mock.calls[0];
    expect(context.track_ids).toEqual([2, 3]);
    expect(context.kind).toEqual({ Search: { query: "l" } });
  });

  it("toggles play when the playing row is clicked", () => {
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, current: 2, playing: true } });
    render(<TracksView view="all" />);

    fireEvent.click(screen.getByText("Alpha"));

    expect(service.togglePlay).toHaveBeenCalled();
    expect(service.playContext).not.toHaveBeenCalled();
  });

  it("plays the view from its first row with the Play button", () => {
    render(<TracksView view="all" />);

    fireEvent.click(screen.getByRole("button", { name: "Play" }));

    const [context, start] = service.playContext.mock.calls[0];
    expect(context.track_ids).toEqual([2, 3, 1]);
    expect(start).toBe(2);
  });

  it("turns shuffle on, then plays, with the Shuffle button", async () => {
    render(<TracksView view="all" />);

    fireEvent.click(screen.getByRole("button", { name: "Shuffle" }));

    await vi.waitFor(() => expect(service.playContext).toHaveBeenCalled());
    expect(service.setShuffle).toHaveBeenCalledWith(true);
    expect(service.setShuffle.mock.invocationCallOrder[0]).toBeLessThan(
      service.playContext.mock.invocationCallOrder[0],
    );
  });

  it("filters the view through the search box", () => {
    render(<TracksView view="all" />);

    fireEvent.change(screen.getByRole("searchbox"), { target: { value: "alp" } });

    expect(screen.queryByText("Bravo")).toBeNull();
    expect(screen.getByText("Alpha")).toBeTruthy();
  });

  it("re-sorts when another sort is chosen", () => {
    render(<TracksView view="all" />);

    fireEvent.change(screen.getByRole("combobox", { name: "Sort" }), {
      target: { value: "title" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Play" }));

    expect(service.playContext.mock.calls[0][0].track_ids).toEqual([2, 1, 3]);
  });

  it("shows the search empty state when nothing matches", () => {
    useUiStore.setState({ query: "zzz" });
    render(<TracksView view="all" />);

    expect(screen.getByText(EMPTY_LABELS.search.title("zzz"))).toBeTruthy();
  });

  it("shows only the empty state in the Liked view for now", () => {
    render(<TracksView view="liked" />);

    expect(screen.getByText(EMPTY_LABELS.liked.title)).toBeTruthy();
  });

  it("shows the artist view of one artist", () => {
    useUiStore.setState({ view: "artist", artist: "Yan" });
    render(<TracksView view="artist" />);

    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Yan");
    expect(screen.queryByText("Bravo")).toBeNull();
    expect(screen.getByText("1 track · 1 s")).toBeTruthy();
  });

  it("clears the selection when the view changes, even for rows that are in both views", () => {
    const { rerender } = render(<TracksView view="all" />);
    fireEvent.click(screen.getByText("Bravo"), { ctrlKey: true });
    expect(useSelectionStore.getState().selection.has(1)).toBe(true);

    useUiStore.setState({ view: "artist", artist: "Zed" });
    rerender(<TracksView view="artist" />);

    expect(screen.getByText("Bravo")).toBeTruthy();
    expect(useSelectionStore.getState().selection.has(1)).toBe(false);
  });

  it("shows a playlist by its name, in playlist order, and plays it as that playlist", () => {
    usePlaylistStore.setState({
      playlists: [{ id: 4, name: "مسیر", track_ids: [3, 1], position: 0 }],
    });
    useUiStore.setState({ view: "playlist", playlistId: 4 });
    const { container } = render(<TracksView view="playlist" />);

    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("مسیر");
    expect(
      Array.from(container.querySelectorAll("[data-track-id]")).map((row) => row.textContent),
    ).toEqual([expect.stringContaining("Charlie"), expect.stringContaining("Bravo")]);
    fireEvent.click(screen.getByText("Bravo"));
    expect(service.playContext).toHaveBeenCalledWith(
      expect.objectContaining({ kind: { Playlist: { id: 4 } }, label: "مسیر", track_ids: [3, 1] }),
      1,
    );
  });

  it("falls back to All tracks when the open playlist is gone", () => {
    usePlaylistStore.setState({ playlists: [] });
    useUiStore.setState({ view: "playlist", playlistId: 4 });
    render(<TracksView view="playlist" />);

    expect(useUiStore.getState().view).toBe("all");
  });

  it("clears the selection when another playlist is opened", () => {
    usePlaylistStore.setState({
      playlists: [
        { id: 4, name: "A", track_ids: [1, 2], position: 0 },
        { id: 5, name: "B", track_ids: [1, 3], position: 1 },
      ],
    });
    useUiStore.setState({ view: "playlist", playlistId: 4 });
    render(<TracksView view="playlist" />);
    useSelectionStore.getState().apply([1, 2], 1, PLAIN_CLICK);
    expect(useSelectionStore.getState().selection.has(1)).toBe(true);

    act(() => useUiStore.getState().openPlaylist(5));

    expect(useSelectionStore.getState().selection.has(1)).toBe(false);
  });
});
