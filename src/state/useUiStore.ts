import { create } from "zustand";

import type { UiState } from "../types/layout";

export const useUiStore = create<UiState>((set) => ({
  queueOpen: false,
  toast: null,
  toggleQueue: () => set((state) => ({ queueOpen: !state.queueOpen })),
  closeQueue: () => set({ queueOpen: false }),
  showToast: (text) => set((state) => ({ toast: { id: (state.toast?.id ?? 0) + 1, text } })),
  clearToast: () => set({ toast: null }),
}));
