import { create } from "zustand";

import { ViewportQueries } from "../services/ViewportQueries";
import { QueuePreference } from "../services/QueuePreference";
import { DEFAULT_VIEW } from "../constants/views";
import type { UiState } from "../types/layout";

export const useUiStore = create<UiState>((set) => {
  /** Only a wide window remembers the choice; opening or closing the overlay leaves it alone. */
  function setQueueOpen(open: boolean): Partial<UiState> {
    if (!ViewportQueries.overlay.matches()) {
      QueuePreference.save(open);
    }
    return { queueOpen: open };
  }

  return {
    // The overlay would cover the list at startup, so it starts closed.
    queueOpen: QueuePreference.load() && !ViewportQueries.overlay.matches(),
    view: DEFAULT_VIEW,
    artist: null,
    playlistId: null,
    query: "",
    sorts: {},
    toast: null,
    revealId: null,
    revealTrack: (id) => set({ revealId: id }),
    clearReveal: () => set({ revealId: null }),
    showView: (view) => set({ view, artist: null, playlistId: null, query: "", revealId: null }),
    openArtist: (artist) =>
      set({ view: "artist", artist, playlistId: null, query: "", revealId: null }),
    // The scroll offset of one playlist means nothing in another, so it is dropped on every open.
    openPlaylist: (id) =>
      set((state) => {
        const scrolls = { ...state.scrolls };
        delete scrolls.playlist;
        return {
          view: "playlist",
          playlistId: id,
          artist: null,
          query: "",
          revealId: null,
          scrolls,
        };
      }),
    setQuery: (query) => set({ query }),
    setSort: (view, sort) => set((state) => ({ sorts: { ...state.sorts, [view]: sort } })),
    prefsLoaded: false,
    markPrefsLoaded: () => set({ prefsLoaded: true }),
    scrolls: {},
    setScroll: (view, top) =>
      set((state) =>
        state.scrolls[view] === top ? state : { scrolls: { ...state.scrolls, [view]: top } },
      ),
    toggleQueue: () => set((state) => setQueueOpen(!state.queueOpen)),
    closeQueue: () => set(setQueueOpen(false)),
    showToast: (text) => set((state) => ({ toast: { id: (state.toast?.id ?? 0) + 1, text } })),
    clearToast: () => set({ toast: null }),
  };
});
