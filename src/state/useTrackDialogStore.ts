import { create } from "zustand";

import type { TrackDialogState } from "../types/menu";

/**
 * The tag editor or Properties dialog opened from a track menu. It lives outside the list, so
 * the dialog stays when an edit empties the view and the list unmounts (a failed file write
 * must stay visible).
 */
export const useTrackDialogStore = create<TrackDialogState>((set) => ({
  dialog: null,
  openEdit: (id) => set({ dialog: { kind: "edit", id } }),
  openProperties: (id) => set({ dialog: { kind: "properties", id } }),
  close: () => set({ dialog: null }),
}));
