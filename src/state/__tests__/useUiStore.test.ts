import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { QUEUE_OPEN_STORAGE_KEY } from "../../constants/queue";

const stubNarrow = (narrow: boolean) =>
  vi.stubGlobal("matchMedia", () => ({
    matches: narrow,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));

/** A fresh store, as at app start, with the window narrow or wide. */
async function startStore(narrow: boolean) {
  vi.resetModules();
  stubNarrow(narrow);
  return (await import("../useUiStore")).useUiStore;
}

describe("useUiStore queue drawer", () => {
  beforeEach(() => window.localStorage.clear());
  afterEach(() => vi.unstubAllGlobals());

  it("remembers the open state in a wide window", async () => {
    const store = await startStore(false);
    store.getState().toggleQueue();
    expect(window.localStorage.getItem(QUEUE_OPEN_STORAGE_KEY)).toBe("1");
    expect((await startStore(false)).getState().queueOpen).toBe(true);
  });

  it("starts closed in a narrow window even if remembered open", async () => {
    window.localStorage.setItem(QUEUE_OPEN_STORAGE_KEY, "1");
    expect((await startStore(true)).getState().queueOpen).toBe(false);
  });

  it("does not overwrite the wide preference when the overlay is opened or closed", async () => {
    window.localStorage.setItem(QUEUE_OPEN_STORAGE_KEY, "1");
    const store = await startStore(true);
    store.getState().toggleQueue();
    expect(store.getState().queueOpen).toBe(true);
    store.getState().closeQueue();
    expect(window.localStorage.getItem(QUEUE_OPEN_STORAGE_KEY)).toBe("1");
  });

  it("survives storage that throws", async () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("denied");
    });
    const store = await startStore(false);
    expect(() => store.getState().toggleQueue()).not.toThrow();
    expect(store.getState().queueOpen).toBe(true);
    vi.restoreAllMocks();
  });
});

describe("useUiStore views", () => {
  it("starts on All tracks with no search and no chosen sorts", async () => {
    const state = (await startStore(false)).getState();
    expect([state.view, state.artist, state.query, state.sorts]).toEqual(["all", null, "", {}]);
  });

  it("opens an artist and clears the search", async () => {
    const store = await startStore(false);
    store.getState().setQuery("pish");
    store.getState().openArtist("Example");
    expect(store.getState()).toMatchObject({ view: "artist", artist: "Example", query: "" });
  });

  it("leaves the artist when another view opens", async () => {
    const store = await startStore(false);
    store.getState().openArtist("Example");
    store.getState().showView("liked");
    expect(store.getState()).toMatchObject({ view: "liked", artist: null });
  });

  it("keeps a sort per view", async () => {
    const store = await startStore(false);
    store.getState().setSort("all", "title");
    store.getState().setSort("recent", "duration");
    expect(store.getState().sorts).toEqual({ all: "title", recent: "duration" });
  });
});

describe("useUiStore scroll positions", () => {
  it("keeps a position per view and ignores a repeated one", async () => {
    const store = await startStore(false);
    store.getState().setScroll("all", 120);
    const before = store.getState().scrolls;

    store.getState().setScroll("all", 120);
    store.getState().setScroll("recent", 40);

    expect(store.getState().scrolls).toEqual({ all: 120, recent: 40 });
    expect(before).toEqual({ all: 120 });
  });
});

describe("useUiStore openPlaylist", () => {
  it("drops the playlist scroll offset, so another playlist starts at the top", async () => {
    const store = await startStore(false);
    store.getState().setScroll("playlist", 300);
    store.getState().setScroll("all", 50);

    store.getState().openPlaylist(2);

    expect(store.getState().scrolls).toEqual({ all: 50 });
    expect(store.getState().playlistId).toBe(2);
  });
});
