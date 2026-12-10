import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/LibraryService", () => ({
  LibraryService: {
    listTracks: vi.fn(),
    folderStatus: vi.fn(),
    rescan: vi.fn(),
    chooseFolder: vi.fn(),
    onChanged: vi.fn(),
    onScanProgress: vi.fn(),
    onScanFinished: vi.fn(),
    onFolderStatus: vi.fn(),
    onNewTracks: vi.fn(),
  },
}));

import { LibraryService } from "../../services/LibraryService";
import type { FolderStatus } from "../../types/generated/FolderStatus";
import type { ScanReport } from "../../types/generated/ScanReport";
import type { Track } from "../../types/generated/Track";
import { useLibraryStore } from "../useLibraryStore";
import { useUiStore } from "../useUiStore";

const service = vi.mocked(LibraryService);

function track(id: number, title: string): Track {
  return {
    id,
    rel_path: `${title}.mp3`,
    file_name: `${title}.mp3`,
    format: "Mp3",
    duration_ms: 1000,
    title,
    title_source: "Tags",
    artist: null,
    artist_source: "FileName",
    album: null,
    cover_path: null,
    first_seen_at: 0,
    is_new: false,
    needs_tags: false,
    liked: false,
    play_count: 0,
    last_error: null,
  } as Track;
}

const folder: FolderStatus = {
  path: "/music",
  exists: true,
  watching: false,
  watch_error: null,
  counts_by_format: [["Mp3", 2]],
  last_scan_at: 1700000000,
};

const report: ScanReport = {
  added: 0,
  updated: 0,
  missing: 0,
  restored: 0,
  total: 2,
  finished_at: 1,
};

describe("useLibraryStore", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    useLibraryStore.setState({
      tracksById: {},
      order: [],
      folder: null,
      scanning: false,
      progress: null,
      loadError: null,
    });
  });

  it("applies add, update and remove from library:changed", () => {
    const { applyChange } = useLibraryStore.getState();

    applyChange({ changed: [track(1, "a"), track(2, "b")], removed: [] });
    expect(useLibraryStore.getState().order).toEqual([1, 2]);

    applyChange({ changed: [track(2, "b2")], removed: [1] });
    const state = useLibraryStore.getState();
    expect(state.order).toEqual([2]);
    expect(state.tracksById[2].title).toBe("b2");
    expect(state.tracksById[1]).toBeUndefined();
  });

  it("loads folder status and tracks on start and follows events", async () => {
    const handlers: Record<string, (payload: never) => void> = {};
    const unsubscribe = vi.fn();
    const subscribe = (name: string) => async (handler: (payload: never) => void) => {
      handlers[name] = handler;
      return unsubscribe;
    };
    service.onChanged.mockImplementation(subscribe("changed"));
    service.onScanProgress.mockImplementation(subscribe("progress"));
    service.onScanFinished.mockImplementation(subscribe("finished"));
    service.onFolderStatus.mockImplementation(subscribe("status"));
    service.onNewTracks.mockImplementation(subscribe("newTracks"));
    service.folderStatus.mockResolvedValue(folder);
    service.listTracks.mockResolvedValue([track(1, "a")]);

    const stop = await useLibraryStore.getState().start();
    expect(useLibraryStore.getState().folder).toEqual(folder);
    expect(useLibraryStore.getState().order).toEqual([1]);

    handlers.progress({ seen: 3, read: 1 } as never);
    expect(useLibraryStore.getState().scanning).toBe(true);
    handlers.finished(report as never);
    expect(useLibraryStore.getState().scanning).toBe(false);

    stop();
    expect(unsubscribe).toHaveBeenCalledTimes(5);
  });

  it("toasts new downloads without adding the tracks a second time", async () => {
    const { handlers } = captureSubscriptions();
    service.folderStatus.mockResolvedValue(folder);
    service.listTracks.mockResolvedValue([]);
    useUiStore.setState({ toast: null });
    const stop = await useLibraryStore.getState().start();

    handlers.newTracks({ tracks: [track(1, "a"), track(2, "b")] } as never);

    expect(useUiStore.getState().toast?.text).toBe("2 new tracks from Telegram");
    expect(useLibraryStore.getState().order).toEqual([]);
    stop();
  });

  function captureSubscriptions() {
    const handlers: Record<string, (payload: never) => void> = {};
    const unsubscribe = vi.fn();
    const subscribe = (name: string) => async (handler: (payload: never) => void) => {
      handlers[name] = handler;
      return unsubscribe;
    };
    service.onChanged.mockImplementation(subscribe("changed"));
    service.onScanProgress.mockImplementation(subscribe("progress"));
    service.onScanFinished.mockImplementation(subscribe("finished"));
    service.onFolderStatus.mockImplementation(subscribe("status"));
    service.onNewTracks.mockImplementation(subscribe("newTracks"));
    return { handlers, unsubscribe };
  }

  it("removes its listeners when the initial load fails, and can start again", async () => {
    const { unsubscribe } = captureSubscriptions();
    service.folderStatus.mockRejectedValueOnce({ code: "internal", message: "boom" });
    service.listTracks.mockResolvedValue([]);

    await expect(useLibraryStore.getState().start()).rejects.toBeDefined();
    expect(unsubscribe).toHaveBeenCalledTimes(5);

    service.folderStatus.mockResolvedValue(folder);
    const stop = await useLibraryStore.getState().start();
    expect(service.onChanged).toHaveBeenCalledTimes(2);
    stop();
  });

  it("keeps the core's error when the library cannot load, and clears it after a good start", async () => {
    captureSubscriptions();
    service.folderStatus.mockResolvedValue(folder);
    service.listTracks.mockRejectedValueOnce({ code: "database", message: "disk is read-only" });

    await expect(useLibraryStore.getState().start()).rejects.toBeDefined();
    expect(useLibraryStore.getState().loadError).toEqual({
      code: "database",
      message: "disk is read-only",
    });

    service.listTracks.mockResolvedValue([]);
    const stop = await useLibraryStore.getState().start();
    expect(useLibraryStore.getState().loadError).toBeNull();
    stop();
  });

  it("subscribes once when started twice", async () => {
    captureSubscriptions();
    service.folderStatus.mockResolvedValue(folder);
    service.listTracks.mockResolvedValue([]);

    const [first, second] = [
      useLibraryStore.getState().start(),
      useLibraryStore.getState().start(),
    ];
    const stop = await first;
    await second;

    expect(service.onChanged).toHaveBeenCalledTimes(1);
    stop();
  });

  it("keeps events that arrive while the snapshot loads", async () => {
    const { handlers } = captureSubscriptions();
    let resolveTracks: (tracks: Track[]) => void = () => {};
    service.folderStatus.mockResolvedValue(folder);
    service.listTracks.mockReturnValue(new Promise((resolve) => (resolveTracks = resolve)));

    const starting = useLibraryStore.getState().start();
    await vi.waitFor(() => expect(handlers.changed).toBeDefined());
    handlers.changed({ changed: [track(2, "live")], removed: [1] } as never);
    handlers.status({ ...folder, path: "/newer" } as never);
    resolveTracks([track(1, "a")]);
    const stop = await starting;

    const state = useLibraryStore.getState();
    expect(state.order).toEqual([2]);
    expect(state.folder?.path).toBe("/newer");
    stop();
  });

  it("returns the scan report and clears scanning, also when the scan fails", async () => {
    service.rescan.mockResolvedValueOnce(report);
    await expect(useLibraryStore.getState().rescan()).resolves.toEqual(report);
    expect(useLibraryStore.getState().scanning).toBe(false);

    service.rescan.mockRejectedValueOnce({ code: "internal", message: "x" });
    await expect(useLibraryStore.getState().rescan()).rejects.toBeDefined();
    expect(useLibraryStore.getState().scanning).toBe(false);
  });

  it("stores the folder status returned by chooseFolder", async () => {
    service.chooseFolder.mockResolvedValue(folder);
    await useLibraryStore.getState().chooseFolder("/music");
    expect(service.chooseFolder).toHaveBeenCalledWith("/music");
    expect(useLibraryStore.getState().folder).toEqual(folder);
  });
});
