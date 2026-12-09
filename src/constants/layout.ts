import type { NavItem } from "../types/layout";
import type { ViewRoute } from "../types/view";
import { VIEW_LABELS } from "./labels";

export const NAV_ITEMS: readonly NavItem[] = [
  { id: "all", label: VIEW_LABELS.all.title, icon: "library" },
  { id: "recent", label: VIEW_LABELS.recent.title, icon: "clock" },
  { id: "artists", label: VIEW_LABELS.artists.title, icon: "users" },
  { id: "liked", label: VIEW_LABELS.liked.title, icon: "heart" },
  { id: "needsTags", label: VIEW_LABELS.needsTags.title, icon: "tag" },
];

/** The nav item whose count turns to the warning color when above zero. */
export const NEEDS_TAGS_NAV_ID = "needsTags";
/** The Artist view belongs to the Artists item, so that item stays marked while one artist is open. */
export const NAV_ID_OF_VIEW: Partial<Record<ViewRoute, ViewRoute>> = { artist: "artists" };

export const PLAYLISTS_HEADING = "Playlists";
export const BRAND_MARK = "D";
export const BRAND_NAME = "Dropify";
export const QUEUE_DRAWER_ID = "queue-drawer";

/** At and below this width the queue drawer overlays the list instead of sitting beside it (FR-001-8). */
export const QUEUE_OVERLAY_QUERY = "(max-width: 1100px)";

/** At and below this width the sidebar folder box is hidden, so Rescan moves to the view header (FR-001-8). */
export const NARROW_WINDOW_QUERY = "(max-width: 760px)";

/** The parts of the page the overlay drawer covers; they stop taking focus while it is open. */
export const OVERLAY_BACKGROUND_SELECTOR = ".side, .main";

/** Gap in px a popup menu keeps from the window edge. */
export const MENU_VIEWPORT_MARGIN = 8;
