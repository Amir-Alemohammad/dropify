import type { NavItem } from "../types/layout";

export const NAV_ITEMS: readonly NavItem[] = [
  { id: "all", label: "All tracks", icon: "library" },
  { id: "recent", label: "Recently added", icon: "clock" },
  { id: "artists", label: "Artists", icon: "users" },
  { id: "liked", label: "Liked", icon: "heart" },
  { id: "needs-tags", label: "Needs tags", icon: "tag" },
];

export const NEEDS_TAGS_NAV_ID = "needs-tags";
export const PLAYLISTS_HEADING = "Playlists";
export const BRAND_MARK = "D";
export const BRAND_NAME = "Dropify";
export const DEFAULT_VIEW_TITLE = "All tracks";
export const QUEUE_DRAWER_ID = "queue-drawer";

/** At and below this width the queue drawer overlays the list instead of sitting beside it (FR-001-8). */
export const QUEUE_OVERLAY_QUERY = "(max-width: 1100px)";

/** The parts of the page the overlay drawer covers; they stop taking focus while it is open. */
export const OVERLAY_BACKGROUND_SELECTOR = ".side, .main";
