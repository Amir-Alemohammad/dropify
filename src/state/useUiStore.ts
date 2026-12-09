import { create } from "zustand";

import { QueuePreference } from "../services/QueuePreference";
import type { UiState } from "../types/layout";

export const useUiStore = create<UiState>((set) => {
  function setQueueOpen(open: boolean): Partial<UiState> {
    QueuePreference.save(open);
    return { queueOpen: open };
  }

  return {
    queueOpen: QueuePreference.load(),
    toast: null,
    toggleQueue: () => set((state) => setQueueOpen(!state.queueOpen)),
    closeQueue: () => set(setQueueOpen(false)),
    showToast: (text) => set((state) => ({ toast: { id: (state.toast?.id ?? 0) + 1, text } })),
    clearToast: () => set({ toast: null }),
  };
});
