import { create } from "zustand";

import { LibraryService } from "../services/LibraryService";
import type { FolderStatus } from "../types/generated/FolderStatus";
import type { LibraryChanged } from "../types/generated/LibraryChanged";
import type { LibraryState } from "../types/library";
import { LibraryChange } from "./LibraryChange";

/** Resolves to the unsubscribe function; set while started, so a second `start()` shares it. */
let started: Promise<() => void> | null = null;

export const useLibraryStore = create<LibraryState>((set, get) => {
  /** Events that arrive while the initial snapshot loads are held back, then replayed on top of it. */
  async function subscribeAndLoad(): Promise<() => void> {
    const held: { changes: LibraryChanged[]; folder: FolderStatus | null; loading: boolean } = {
      changes: [],
      folder: null,
      loading: true,
    };
    const unsubscribers = await Promise.all([
      LibraryService.onChanged((change) =>
        held.loading ? held.changes.push(change) : get().applyChange(change),
      ),
      LibraryService.onScanProgress((progress) => set({ scanning: true, progress })),
      LibraryService.onScanFinished(() => set({ scanning: false, progress: null })),
      LibraryService.onFolderStatus((folder) =>
        held.loading ? (held.folder = folder) : set({ folder }),
      ),
    ]);
    const unsubscribeAll = () => unsubscribers.forEach((unsubscribe) => unsubscribe());
    try {
      const [folder, tracks] = await Promise.all([
        LibraryService.folderStatus(),
        LibraryService.listTracks(),
      ]);
      held.loading = false;
      set({ folder: held.folder ?? folder, ...LibraryChange.fromTracks(tracks) });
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

    start: () => {
      started ??= subscribeAndLoad().catch((failure) => {
        started = null;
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
