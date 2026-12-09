import type { Selection } from "../services/library/Selection";
import type { TrackId } from "./generated/TrackId";

/** How a click on a row asks to change the selection. */
export interface ClickModifiers {
  /** Ctrl (or Cmd) held: add or remove the row. */
  toggle: boolean;
  /** Shift held: select from the anchor to the row. */
  range: boolean;
}

export interface SelectionState {
  selection: Selection;
  /** Applies a click on `id` over the visible `order`. */
  apply: (order: readonly TrackId[], id: TrackId, modifiers: ClickModifiers) => void;
  /** Forgets rows that are no longer shown. */
  keepOnly: (order: readonly TrackId[]) => void;
  clear: () => void;
}
