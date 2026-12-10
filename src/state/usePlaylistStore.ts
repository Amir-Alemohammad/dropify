import { create } from "zustand";

import { PlaylistService } from "../services/PlaylistService";
import { TauriBridge } from "../services/TauriBridge";
import type { PlaylistStoreState } from "../types/playlist";
import { LibraryPresence } from "./LibraryPresence";
import { useLibraryStore } from "./useLibraryStore";

/** Resolves to the unsubscribe function; set while started, so a second `start()` shares it. */
let started: Promise<() => void> | null = null;

export const usePlaylistStore = create<PlaylistStoreState>((set) => {
  /** A newer answer (a refetch or a playlists:changed) is never overwritten by an older one. */
  let latest = 0;

  async function refetch(): Promise<void> {
    const mine = ++latest;
    try {
      const playlists = await PlaylistService.list();
      if (mine === latest) {
        set({ playlists });
      }
    } catch (failure) {
      console.error("Playlists could not be refreshed.", failure);
    }
  }

  async function subscribeAndLoad(): Promise<() => void> {
    const presence = new LibraryPresence();
    presence.observe(useLibraryStore.getState());
    const unsubscribers = await Promise.all([
      PlaylistService.onChanged((playlists) => {
        latest += 1;
        set({ playlists });
      }),
      // A scan hiding or restoring tracks changes what playlists list, without a playlists event (R90).
      // Watching the library's track ids (not its events) ignores likes and tag edits, and the
      // first snapshot, whatever order the stores start in.
      Promise.resolve(
        useLibraryStore.subscribe((library) => {
          if (presence.observe(library)) {
            void refetch();
          }
        }),
      ),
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
