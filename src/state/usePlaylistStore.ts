import { create } from "zustand";

import { LibraryService } from "../services/LibraryService";
import { PlaylistService } from "../services/PlaylistService";
import { TauriBridge } from "../services/TauriBridge";
import type { PlaylistStoreState } from "../types/playlist";
import { LibraryPresence } from "./LibraryPresence";
import { useLibraryStore } from "./useLibraryStore";

/** Resolves to the unsubscribe function; set while started, so a second `start()` shares it. */
let started: Promise<() => void> | null = null;

export const usePlaylistStore = create<PlaylistStoreState>((set) => {
  async function refetch(): Promise<void> {
    try {
      set({ playlists: await PlaylistService.list() });
    } catch (failure) {
      console.error("Playlists could not be refreshed.", failure);
    }
  }

  async function subscribeAndLoad(): Promise<() => void> {
    const presence = new LibraryPresence(useLibraryStore.getState().order);
    const unsubscribers = await Promise.all([
      PlaylistService.onChanged((playlists) => set({ playlists })),
      // A scan hiding or restoring tracks changes what playlists list, without a playlists event (R90).
      LibraryService.onChanged((change) => {
        if (presence.absorb(change)) {
          void refetch();
        }
      }),
    ]);
    const unsubscribeAll = () => unsubscribers.forEach((unsubscribe) => unsubscribe());
    try {
      set({ playlists: await PlaylistService.list(), loadError: null });
    } catch (failure) {
      unsubscribeAll();
      throw failure;
    }
    return () => {
      started = null;
      unsubscribeAll();
    };
  }

  return {
    playlists: [],
    loadError: null,

    start: () => {
      started ??= subscribeAndLoad().catch((failure: unknown) => {
        started = null;
        set({ loadError: TauriBridge.toPayload(failure) });
        throw failure;
      });
      return started;
    },
  };
});
