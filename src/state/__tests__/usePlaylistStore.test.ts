import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlaylistService", () => ({
  PlaylistService: { list: vi.fn(), onChanged: vi.fn() },
}));
import { PlaylistService } from "../../services/PlaylistService";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import type { FolderStatus } from "../../types/generated/FolderStatus";
import type { Playlist } from "../../types/generated/Playlist";
import { useLibraryStore } from "../useLibraryStore";
import { usePlaylistStore } from "../usePlaylistStore";

const playlists = vi.mocked(PlaylistService);

const road: Playlist = { id: 1, name: "Road", track_ids: [1, 2], position: 0 };
const gym: Playlist = { id: 2, name: "Gym", track_ids: [2], position: 1 };

let onPlaylists: (all: Playlist[]) => void;
const unsubscribePlaylists = vi.fn();

const folder = { path: "/music" } as FolderStatus;

function loadLibrary(ids: number[]) {
  useLibraryStore.setState({
    folder,
    order: ids,
    tracksById: Object.fromEntries(ids.map((id) => [id, makeTrack(id)])),
  });
}

function applyChange(change: { changed: number[]; removed: number[]; liked?: boolean }) {
  useLibraryStore.getState().applyChange({
    changed: change.changed.map((id) => makeTrack(id, { liked: change.liked ?? false })),
    removed: change.removed,
  });
}

describe("usePlaylistStore", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    usePlaylistStore.setState({ playlists: [], loadError: null });
    loadLibrary([1, 2]);
    playlists.list.mockResolvedValue([road]);
    playlists.onChanged.mockImplementation(async (handler) => {
      onPlaylists = handler;
      return unsubscribePlaylists;
    });
  });

  async function started() {
    return usePlaylistStore.getState().start();
  }

  it("loads the playlists on start", async () => {
    const stop = await started();

    expect(usePlaylistStore.getState().playlists).toEqual([road]);
    stop();
  });

  it("replaces its list when playlists:changed arrives", async () => {
    const stop = await started();

    onPlaylists([road, gym]);

    expect(usePlaylistStore.getState().playlists).toEqual([road, gym]);
    stop();
  });

  it("start is idempotent and stop unsubscribes", async () => {
    const first = started();
    const second = started();
    const stop = await first;
    await second;

    expect(playlists.onChanged).toHaveBeenCalledTimes(1);
    stop();
    expect(unsubscribePlaylists).toHaveBeenCalledTimes(1);
  });

  it("does not leak subscriptions when the load fails, and can start again", async () => {
    playlists.list.mockRejectedValueOnce({ code: "Database", message: "down" });

    await expect(started()).rejects.toBeTruthy();
    expect(unsubscribePlaylists).toHaveBeenCalledTimes(1);
    expect(usePlaylistStore.getState().loadError).toEqual({ code: "Database", message: "down" });
    const stop = await started();
    stop();
  });

  it("refetches once when tracks are added after the library loaded (R90)", async () => {
    const stop = await started();
    playlists.list.mockResolvedValueOnce([road, gym]);

    applyChange({ changed: [3], removed: [] });
    await vi.waitFor(() => expect(usePlaylistStore.getState().playlists).toEqual([road, gym]));

    expect(playlists.list).toHaveBeenCalledTimes(2);
    stop();
  });

  it("refetches once when a track is removed", async () => {
    const stop = await started();

    applyChange({ changed: [], removed: [2] });

    await vi.waitFor(() => expect(playlists.list).toHaveBeenCalledTimes(2));
    stop();
  });

  it("with the real boot order, the library loading and then a like never refetch", async () => {
    useLibraryStore.setState({ folder: null, order: [], tracksById: {} });
    const stop = await started();

    loadLibrary([1, 2]);
    applyChange({ changed: [1], removed: [], liked: true });
    applyChange({ changed: [2], removed: [] });

    expect(playlists.list).toHaveBeenCalledTimes(1);
    applyChange({ changed: [3], removed: [] });
    await vi.waitFor(() => expect(playlists.list).toHaveBeenCalledTimes(2));
    stop();
  });

  it("stops following the library once stopped", async () => {
    const stop = await started();
    stop();

    applyChange({ changed: [], removed: [2] });

    expect(playlists.list).toHaveBeenCalledTimes(1);
  });
});
