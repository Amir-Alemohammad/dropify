import { create } from "zustand";

import { LibraryService } from "../services/LibraryService";
import type { LibraryState } from "../types/library";
import { LibraryChange } from "./LibraryChange";

export const useLibraryStore = create<LibraryState>((set, get) => ({
  tracksById: {},
  order: [],
  folder: null,
  scanning: false,
  progress: null,

  start: async () => {
    const unsubscribers = await Promise.all([
      LibraryService.onChanged((change) => get().applyChange(change)),
      LibraryService.onScanProgress((progress) => set({ scanning: true, progress })),
      LibraryService.onScanFinished(() => set({ scanning: false, progress: null })),
      LibraryService.onFolderStatus((folder) => set({ folder })),
    ]);
    const [folder, tracks] = await Promise.all([
      LibraryService.folderStatus(),
      LibraryService.listTracks(),
    ]);
    set({ folder, ...LibraryChange.fromTracks(tracks) });
    return () => unsubscribers.forEach((unsubscribe) => unsubscribe());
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
}));
