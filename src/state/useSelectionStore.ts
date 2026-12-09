import { create } from "zustand";

import { Selection } from "../services/library/Selection";
import type { SelectionState } from "../types/selection";

/** The selected rows of the open list; a store so Esc can clear it from the window listener. */
export const useSelectionStore = create<SelectionState>((set) => ({
  selection: Selection.empty(),
  apply: (order, id, modifiers) =>
    set((state) => ({ selection: state.selection.apply(order, id, modifiers) })),
  keepOnly: (order) => set((state) => ({ selection: state.selection.keepOnly(order) })),
  clear: () => set((state) => ({ selection: state.selection.clear() })),
}));
