import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlaylistService", () => ({
  PlaylistService: { list: vi.fn(), onChanged: vi.fn() },
}));
vi.mock("../../services/LibraryService", () => ({
  LibraryService: { onChanged: vi.fn() },
}));

import { LibraryService } from "../../services/LibraryService";
import { PlaylistService } from "../../services/PlaylistService";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import type { LibraryChanged } from "../../types/generated/LibraryChanged";
import type { Playlist } from "../../types/generated/Playlist";
import { useLibraryStore } from "../useLibraryStore";
import { usePlaylistStore } from "../usePlaylistStore";

const playlists = vi.mocked(PlaylistService);
const library = vi.mocked(LibraryService);

const road: Playlist = { id: 1, name: "Road", track_ids: [1, 2], position: 0 };
const gym: Playlist = { id: 2, name: "Gym", track_ids: [2], position: 1 };

let onPlaylists: (all: Playlist[]) => void;
let onLibrary: (change: LibraryChanged) => void;
const unsubscribePlaylists = vi.fn();
const unsubscribeLibrary = vi.fn();

describe("usePlaylistStore", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    usePlaylistStore.setState({ playlists: [], loadError: null });
    useLibraryStore.setState({ tracksById: { 1: makeTrack(1), 2: makeTrack(2) }, order: [1, 2] });
    playlists.list.mockResolvedValue([road]);
    playlists.onChanged.mockImplementation(async (handler) => {
      onPlaylists = handler;
      return unsubscribePlaylists;
    });
    library.onChanged.mockImplementation(async (handler) => {
      onLibrary = handler;
      return unsubscribeLibrary;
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

  it("start is idempotent and stop unsubscribes both listeners", async () => {
    const first = started();
    const second = started();
    const stop = await first;
    await second;

    expect(playlists.onChanged).toHaveBeenCalledTimes(1);
    stop();
    expect(unsubscribePlaylists).toHaveBeenCalledTimes(1);
    expect(unsubscribeLibrary).toHaveBeenCalledTimes(1);
  });

  it("does not leak subscriptions when the load fails, and can start again", async () => {
    playlists.list.mockRejectedValueOnce({ code: "Database", message: "down" });

    await expect(started()).rejects.toBeTruthy();
    expect(unsubscribePlaylists).toHaveBeenCalledTimes(1);
    expect(usePlaylistStore.getState().loadError).toEqual({ code: "Database", message: "down" });
    const stop = await started();
    stop();
  });

  it("refetches when library:changed brings back a track it did not know (R90)", async () => {
    const stop = await started();
    playlists.list.mockResolvedValueOnce([road, gym]);

    onLibrary({ changed: [makeTrack(3)], removed: [] });
    await vi.waitFor(() => expect(usePlaylistStore.getState().playlists).toEqual([road, gym]));

    expect(playlists.list).toHaveBeenCalledTimes(2);
    stop();
  });

  it("refetches when library:changed removes a track", async () => {
    const stop = await started();

    onLibrary({ changed: [], removed: [2] });

    await vi.waitFor(() => expect(playlists.list).toHaveBeenCalledTimes(2));
    stop();
  });

  it("does not refetch for a like or a tag edit on a known track", async () => {
    const stop = await started();

    onLibrary({ changed: [makeTrack(1, { liked: true })], removed: [] });

    expect(playlists.list).toHaveBeenCalledTimes(1);
    stop();
  });
});
