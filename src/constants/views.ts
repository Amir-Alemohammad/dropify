import type { TrackViewId, ViewRoute } from "../types/view";

/** Above this many rows the track list renders only the visible window. */
export const VIRTUALIZE_ABOVE = 2000;
/** "Recently added" lists tracks first seen within this many days (FR-006-13). */
export const RECENT_DAYS = 30;
export const SEARCH_BUDGET_MS = 50;
export const SECONDS_PER_DAY = 86_400;

/** The view the app opens on when nothing usable was saved. */
export const DEFAULT_VIEW: ViewRoute = "all";
export const VIEW_ROUTES: readonly ViewRoute[] = [
  "all",
  "recent",
  "liked",
  "needsTags",
  "artist",
  "playlist",
  "artists",
];

/** Views that keep their own order: no sort to choose, no sortable column headers. */
export const OWN_ORDER_VIEWS: readonly ViewRoute[] = ["playlist"];

/** The track view each unparameterised play context came from. */
export const NAMED_CONTEXT_VIEWS: Record<"All" | "Recent" | "Liked" | "NeedsTags", TrackViewId> = {
  All: "all",
  Recent: "recent",
  Liked: "liked",
  NeedsTags: "needsTags",
};
