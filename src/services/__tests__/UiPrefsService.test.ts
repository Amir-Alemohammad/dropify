import { beforeEach, describe, expect, it } from "vitest";

import { UI_PREFS_SAVE_INTERVAL_MS } from "../../constants/uiPrefs";
import { useUiStore } from "../../state/useUiStore";
import type { UiPrefs } from "../../types/generated/UiPrefs";
import type { PrefsTimer, UiPrefsStorage } from "../../types/uiPrefs";
import { UiPrefsService } from "../UiPrefsService";

class FakeTimer implements PrefsTimer {
  pending = new Map<number, { callback: () => void; delay: number }>();
  private next = 1;

  schedule(callback: () => void, delayMs: number): number {
    this.pending.set(this.next, { callback, delay: delayMs });
    return this.next++;
  }

  cancel(handle: number): void {
    this.pending.delete(handle);
  }

  fire(): void {
    const due = [...this.pending.values()];
    this.pending.clear();
    due.forEach((entry) => entry.callback());
  }
}

class FakeStorage implements UiPrefsStorage {
  saved: UiPrefs[] = [];
  loadFailure: Error | null = null;

  constructor(private stored: UiPrefs) {}

  async load(): Promise<UiPrefs> {
    if (this.loadFailure) {
      throw this.loadFailure;
    }
    return this.stored;
  }

  async save(ui: UiPrefs): Promise<void> {
    this.saved.push(ui);
  }
}

const EMPTY: UiPrefs = { last_view: "", sort_by_view: {}, scroll_by_view: {} };

function setVisibility(state: DocumentVisibilityState): void {
  Object.defineProperty(document, "visibilityState", { value: state, configurable: true });
}

function setup(stored: UiPrefs = EMPTY) {
  const timer = new FakeTimer();
  const storage = new FakeStorage(stored);
  const service = new UiPrefsService(storage, timer, window);
  return { timer, storage, service };
}

describe("UiPrefsService", () => {
  beforeEach(() => {
    useUiStore.setState({
      view: "all",
      artist: null,
      query: "",
      sorts: {},
      scrolls: {},
      prefsLoaded: false,
    });
  });

  it("restores the last view, the sort and the scroll per view", async () => {
    const { service } = setup({
      last_view: "recent",
      sort_by_view: { all: "title", recent: "duration" },
      scroll_by_view: { all: 640, recent: 12 },
    });

    await service.start();

    const state = useUiStore.getState();
    expect(state.view).toBe("recent");
    expect(state.sorts).toEqual({ all: "title", recent: "duration" });
    expect(state.scrolls).toEqual({ all: 640, recent: 12 });
  });

  it("falls back to the defaults for a removed view or an unknown sort key", async () => {
    const { service } = setup({
      last_view: "podcasts",
      sort_by_view: { all: "loudness", gone: "title", liked: "artist" },
      scroll_by_view: { gone: 5, all: 7 },
    });

    await service.start();

    const state = useUiStore.getState();
    expect(state.view).toBe("all");
    expect(state.sorts).toEqual({ liked: "artist" });
    expect(state.scrolls).toEqual({ all: 7 });
  });

  it("ignores a stored sort for the playlist view, which keeps its own order", async () => {
    const { service } = setup({
      last_view: "all",
      sort_by_view: { playlist: "title", liked: "artist" },
      scroll_by_view: {},
    });

    await service.start();

    expect(useUiStore.getState().sorts).toEqual({ liked: "artist" });
  });

  it("raises prefsLoaded after restoring, and also when loading fails", async () => {
    await setup().service.start();
    expect(useUiStore.getState().prefsLoaded).toBe(true);

    useUiStore.setState({ prefsLoaded: false });
    const failing = setup();
    failing.storage.loadFailure = new Error("offline");
    await failing.service.start();
    expect(useUiStore.getState().prefsLoaded).toBe(true);
  });

  it("opens the Artists grid for a stored Artist view", async () => {
    await setup({ ...EMPTY, last_view: "artist" }).service.start();

    expect(useUiStore.getState().view).toBe("artists");
  });

  it("opens All tracks for a stored Playlist view, whose id is not kept", async () => {
    await setup({ ...EMPTY, last_view: "playlist" }).service.start();

    expect(useUiStore.getState().view).toBe("all");
  });

  it("starts on the default view when nothing was saved", async () => {
    await setup().service.start();

    expect(useUiStore.getState().view).toBe("all");
  });

  it("does not write while restoring", async () => {
    const { service, timer } = setup({ ...EMPTY, last_view: "liked" });

    await service.start();

    expect(timer.pending.size).toBe(0);
  });

  it("writes once, after the save interval from the first change, with the latest values", async () => {
    const { service, timer, storage } = setup();
    await service.start();

    useUiStore.getState().setSort("all", "title");
    useUiStore.getState().showView("recent");
    useUiStore.getState().setScroll("recent", 300);

    expect(storage.saved).toHaveLength(0);
    expect([...timer.pending.values()].map((entry) => entry.delay)).toEqual([
      UI_PREFS_SAVE_INTERVAL_MS,
    ]);
    timer.fire();
    expect(storage.saved).toEqual([
      { last_view: "recent", sort_by_view: { all: "title" }, scroll_by_view: { recent: 300 } },
    ]);
  });

  it("writes again for a change made after the window closed", async () => {
    const { service, timer, storage } = setup();
    await service.start();

    useUiStore.getState().setSort("all", "title");
    timer.fire();
    useUiStore.getState().setSort("all", "artist");
    timer.fire();

    expect(storage.saved.map((ui) => ui.sort_by_view)).toEqual([
      { all: "title" },
      { all: "artist" },
    ]);
  });

  it("ignores changes that are not remembered", async () => {
    const { service, timer } = setup();
    await service.start();

    useUiStore.getState().setQuery("abc");

    expect(timer.pending.size).toBe(0);
  });

  it("saves the Artist view as Artists, since the artist itself is not remembered", async () => {
    const { service, timer, storage } = setup();
    await service.start();

    useUiStore.getState().openArtist("Googoosh");
    timer.fire();

    expect(storage.saved[0].last_view).toBe("artists");
  });

  it("flushes a pending write on pagehide", async () => {
    const { service, timer, storage } = setup();
    await service.start();
    useUiStore.getState().setSort("all", "title");

    window.dispatchEvent(new Event("pagehide"));

    expect(storage.saved).toHaveLength(1);
    expect(timer.pending.size).toBe(0);
  });

  it("flushes a pending write when the page becomes hidden, not when it becomes visible", async () => {
    const { service, timer, storage } = setup();
    await service.start();
    useUiStore.getState().setSort("all", "title");

    setVisibility("visible");
    document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
    expect(storage.saved).toHaveLength(0);

    setVisibility("hidden");
    document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
    setVisibility("visible");

    expect(storage.saved).toHaveLength(1);
    expect(timer.pending.size).toBe(0);
  });

  it("keeps the save window short enough for a change made just before closing", () => {
    expect(UI_PREFS_SAVE_INTERVAL_MS).toBeLessThanOrEqual(300);
  });

  it("writes nothing on pagehide when nothing changed", async () => {
    const { service, storage } = setup();
    await service.start();

    window.dispatchEvent(new Event("pagehide"));

    expect(storage.saved).toHaveLength(0);
  });

  it("stops following changes after stop()", async () => {
    const { service, timer, storage } = setup();
    const stop = await service.start();

    useUiStore.getState().setSort("all", "title");
    stop();
    useUiStore.getState().setSort("all", "artist");
    window.dispatchEvent(new Event("pagehide"));

    expect(storage.saved).toHaveLength(1);
    expect(timer.pending.size).toBe(0);
  });

  it("keeps the saved preferences untouched when they cannot be loaded", async () => {
    const { service, storage, timer } = setup();
    storage.loadFailure = new Error("offline");

    await service.start();
    useUiStore.getState().setSort("all", "title");

    expect(timer.pending.size).toBe(0);
    expect(storage.saved).toHaveLength(0);
  });
});
