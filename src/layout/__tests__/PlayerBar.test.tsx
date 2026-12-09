import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: {
    playContext: vi.fn(),
    togglePlay: vi.fn(),
    next: vi.fn(),
    previous: vi.fn(),
    setShuffle: vi.fn(),
    cycleRepeat: vi.fn(),
  },
}));

vi.mock("../../services/PlaylistService", () => ({
  PlaylistService: { toggleLike: vi.fn() },
}));

import { PLAYER_LABELS } from "../../constants/labels";
import { PlayerService } from "../../services/PlayerService";
import { PlaylistService } from "../../services/PlaylistService";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { useLibraryStore } from "../../state/useLibraryStore";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useUiStore } from "../../state/useUiStore";
import type { PlayerState } from "../../types/generated/PlayerState";
import type { Track } from "../../types/generated/Track";
import { PlayerBar } from "../PlayerBar";

const service = vi.mocked(PlayerService);
const playlistService = vi.mocked(PlaylistService);

const track = (id: number, title: string, artist: string | null) =>
  ({ id, title, artist, cover_path: null, liked: false, liked_at: null }) as Track;

const playerState = (patch: Partial<PlayerState>): PlayerState => ({
  ...IDLE_PLAYER_STATE,
  ...patch,
});

describe("PlayerBar", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE, queue: null });
    useLibraryStore.setState({
      tracksById: { 1: track(1, "Alpha", "Ann"), 2: track(2, "Beta", null) },
      order: [1, 2],
    });
    useUiStore.setState({ queueOpen: false, toast: null });
  });
  afterEach(cleanup);

  it("shows the empty state when nothing is loaded", () => {
    render(<PlayerBar />);
    expect(screen.getByText("Nothing playing · Pick a track to start")).toBeTruthy();
  });

  it("shows title and artist with automatic direction and a full-text tooltip", () => {
    usePlayerStore.setState({ player: playerState({ current: 1, playing: true }) });
    render(<PlayerBar />);

    const title = screen.getByText("Alpha");
    expect(title.getAttribute("dir")).toBe("auto");
    expect(title.getAttribute("title")).toBe("Alpha");
    expect(screen.getByText("Ann").getAttribute("dir")).toBe("auto");
    expect(screen.getByRole("button", { name: "Pause" })).toBeTruthy();
  });

  it("likes the current track from the heart and reflects the library's like state", () => {
    usePlayerStore.setState({ player: playerState({ current: 1 }) });
    render(<PlayerBar />);

    const heart = screen.getByRole("button", { name: PLAYER_LABELS.like });
    expect(heart.getAttribute("aria-pressed")).toBe("false");
    expect(heart.getAttribute("aria-disabled")).toBeNull();
    fireEvent.click(heart);
    expect(playlistService.toggleLike).toHaveBeenCalledWith(1);

    const liked = { ...track(1, "Alpha", "Ann"), liked: true, liked_at: 9 };
    act(() => useLibraryStore.getState().applyChange({ changed: [liked], removed: [] }));
    expect(heart.getAttribute("aria-pressed")).toBe("true");
  });

  it("starts the whole library from the top when Play is pressed with nothing loaded", () => {
    service.playContext.mockResolvedValue(playerState({ current: 1, playing: true }));
    render(<PlayerBar />);

    fireEvent.click(screen.getByRole("button", { name: "Play" }));

    expect(service.playContext).toHaveBeenCalledWith(
      { kind: "All", label: PLAYER_LABELS.allTracks, track_ids: [1, 2] },
      1,
    );
    expect(service.togglePlay).not.toHaveBeenCalled();
  });

  it("toggles playback when a track is loaded", () => {
    service.togglePlay.mockResolvedValue(playerState({ current: 1, playing: true }));
    usePlayerStore.setState({ player: playerState({ current: 1 }) });
    render(<PlayerBar />);

    fireEvent.click(screen.getByRole("button", { name: "Play" }));
    expect(service.togglePlay).toHaveBeenCalledTimes(1);
  });

  it("marks repeat One with a 1 and shuffle with the accent class", () => {
    usePlayerStore.setState({ player: playerState({ repeat: "One", shuffle: true }) });
    render(<PlayerBar />);

    expect(screen.getByText("1")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Shuffle" }).className).toContain("is-on");
    expect(screen.getByRole("button", { name: "Repeat: one" }).className).toContain("is-on");
  });

  it.each([
    ["Off", "Repeat: off"],
    ["All", "Repeat: all"],
    ["One", "Repeat: one"],
  ] as const)("names the repeat button after its %s mode", (repeat, name) => {
    usePlayerStore.setState({ player: playerState({ repeat }) });
    render(<PlayerBar />);
    expect(screen.getByRole("button", { name })).toBeTruthy();
  });

  it("keeps the queue button working and turns it accent-colored while the drawer is open", () => {
    render(<PlayerBar />);
    const button = screen.getByRole("button", { name: "Show queue" });
    expect(button.className).not.toContain("is-on");

    fireEvent.click(button);

    expect(useUiStore.getState().queueOpen).toBe(true);
    expect(button.className).toContain("is-on");
    fireEvent.click(button);
    expect(button.className).not.toContain("is-on");
  });

  describe("title and artist navigation (R70)", () => {
    beforeEach(() => {
      usePlayerStore.setState({ player: playerState({ current: 1, playing: true }) });
      useUiStore.setState({ view: "recent", artist: null, query: "", revealId: null });
    });

    it("opens the source view of the playing context and asks to scroll to the playing row", () => {
      usePlayerStore.setState({ source: "Liked" });
      render(<PlayerBar />);

      fireEvent.click(screen.getByRole("button", { name: "Alpha" }));

      expect(useUiStore.getState().view).toBe("liked");
      expect(useUiStore.getState().revealId).toBe(1);
    });

    it("opens All tracks when the context was not started in this window", () => {
      usePlayerStore.setState({ source: null });
      render(<PlayerBar />);

      fireEvent.click(screen.getByRole("button", { name: "Alpha" }));

      expect(useUiStore.getState().view).toBe("all");
    });

    it("opens the artist view of an artist context, and the search of a search context", () => {
      usePlayerStore.setState({ source: { Artist: { name: "Ann" } } });
      const { unmount } = render(<PlayerBar />);
      fireEvent.click(screen.getByRole("button", { name: "Alpha" }));
      expect(useUiStore.getState()).toMatchObject({ view: "artist", artist: "Ann", revealId: 1 });
      unmount();

      usePlayerStore.setState({ source: { Search: { query: "alp" } } });
      render(<PlayerBar />);
      fireEvent.click(screen.getByRole("button", { name: "Alpha" }));
      expect(useUiStore.getState()).toMatchObject({ view: "all", query: "alp", revealId: 1 });
    });

    it("opens the artist view for the artist button", () => {
      render(<PlayerBar />);

      fireEvent.click(screen.getByRole("button", { name: "Ann" }));

      expect(useUiStore.getState()).toMatchObject({ view: "artist", artist: "Ann" });
    });

    it("has no artist button for a track without an artist", () => {
      usePlayerStore.setState({ player: playerState({ current: 2 }) });
      render(<PlayerBar />);

      expect(screen.queryByRole("button", { name: "Ann" })).toBeNull();
      expect(screen.getByRole("button", { name: "Beta" })).toBeTruthy();
    });

    it("remembers the context a play started from", async () => {
      service.playContext.mockResolvedValue(playerState({ current: 1 }));
      usePlayerStore.setState({ player: IDLE_PLAYER_STATE, source: null });

      await usePlayerStore
        .getState()
        .playContext({ kind: "Recent", label: "Recently added", track_ids: [1] }, 1);

      expect(usePlayerStore.getState().source).toBe("Recent");
    });
  });
});
