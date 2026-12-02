import { create } from "zustand";

import type { UiState } from "../types/layout";

export const useUiStore = create<UiState>((set) => ({
  queueOpen: false,
  toggleQueue: () => set((state) => ({ queueOpen: !state.queueOpen })),
  closeQueue: () => set({ queueOpen: false }),
}));
