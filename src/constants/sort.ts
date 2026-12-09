import type { SortKey, ViewRoute } from "../types/view";

export const DEFAULT_SORT: SortKey = "added";

/** Sorts every view offers. */
export const COMMON_SORT_KEYS: readonly SortKey[] = [
  "added",
  "title",
  "artist",
  "duration",
  "playCount",
];

/** Every sort a saved preference may name. */
export const SORT_KEYS: readonly SortKey[] = [...COMMON_SORT_KEYS, "liked", "position"];

/** Views that start on another sort than `DEFAULT_SORT`, and offer a sort the others do not. */
export const VIEW_SORTS: Partial<Record<ViewRoute, SortKey>> = {
  liked: "liked",
  playlist: "position",
};

/** One collator for every comparison; callers pass already-normalized text. */
export const SORT_COLLATOR = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });
