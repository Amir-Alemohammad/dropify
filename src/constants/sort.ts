import type { SortKey } from "../types/view";

export const DEFAULT_SORT: SortKey = "added";

export const SORT_KEYS: readonly SortKey[] = ["added", "title", "artist", "duration", "playCount"];

/** One collator for every comparison; callers pass already-normalized text. */
export const SORT_COLLATOR = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });
