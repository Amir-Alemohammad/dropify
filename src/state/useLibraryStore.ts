import { create } from "zustand";

import { LibraryService } from "../services/LibraryService";
import { NewTracksMessage } from "../services/NewTracksMessage";
import { TauriBridge } from "../services/TauriBridge";
import type { HeldEvents, LibraryState } from "../types/library";
import { LibraryChange } from "./LibraryChange";
import { useUiStore } from "./useUiStore";

/** Resolves to the unsubscribe function; set while started, so a second `start()` shares it. */
let started: Promise<() => void> | null = null;

export const useLibraryStore = create<LibraryState>((set, get) => {
  /** Events that arrive while the initial snapshot loads are held back, then replayed on top of it. */
  async function subscribeAndLoad(): Promise<() => void> {
    const held: HeldEvents = { changes: [], folder: null, loading: true };
    const unsubscribers = await Promise.all([
      LibraryService.onChanged((change) =>
        held.loading ? held.changes.push(change) : get().applyChange(change),
      ),
      LibraryService.onScanProgress((progress) => set({ scanning: true, progress })),
      LibraryService.onScanFinished(() => set({ scanning: false, progress: null })),
      LibraryService.onFolderStatus((folder) =>
        held.loading ? (held.folder = folder) : set({ folder }),
      ),
      // The tracks themselves arrive by `library:changed`; this event only announces them.
      LibraryService.onNewTracks(({ tracks }) =>
        useUiStore.getState().showToast(NewTracksMessage.build(tracks)),
      ),
    ]);
    const unsubscribeAll = () => unsubscribers.forEach((unsubscribe) => unsubscribe());
    try {
      const [folder, tracks] = await Promise.all([
        LibraryService.folderStatus(),
        LibraryService.listTracks(),
      ]);
      held.loading = false;
      set({ folder: held.folder ?? folder, loadError: null, ...LibraryChange.fromTracks(tracks) });
      held.changes.forEach((change) => get().applyChange(change));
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
    tracksById: {},
    order: [],
    folder: null,
    scanning: false,
    progress: null,
    loadError: null,

    start: () => {
      started ??= subscribeAndLoad().catch((failure: unknown) => {
        started = null;
        set({ loadError: TauriBridge.toPayload(failure) });
        throw failure;
      });
      return started;
    },

    applyChange: (change) => set((state) => LibraryChange.apply(state, change)),

    rescan: async () => {
      set({ scanning: true });
      try {
        return await LibraryService.rescan();
      } finally {
        set({ scanning: false, progress: null });
      }
    },

    chooseFolder: async (path) => {
      set({ folder: await LibraryService.chooseFolder(path) });
    },
  };
});
