import type { TrackId } from "./generated/TrackId";
import type { IconName } from "./ui";
import type { NavViewId, SortKey, ViewRoute } from "./view";

/** `id` changes on every show, so repeating a message restarts its timer. */
export interface ToastMessage {
  id: number;
  text: string;
}

export interface UiState {
  queueOpen: boolean;
  /** The open view. */
  view: ViewRoute;
  /** The artist the Artist view shows; null in every other view. */
  artist: string | null;
  /** The playlist the Playlist view shows; null in every other view. */
  playlistId: number | null;
  /** Search text; filters the open view and is cleared when the view changes. */
  query: string;
  /** The sort chosen per view; a view with no entry uses the default. */
  sorts: Partial<Record<ViewRoute, SortKey>>;
  /** A track the list should scroll to once it is shown (player bar title); cleared on arrival or navigation. */
  revealId: TrackId | null;
  revealTrack: (id: TrackId) => void;
  clearReveal: () => void;
  showView: (view: ViewRoute) => void;
  openArtist: (artist: string) => void;
  openPlaylist: (id: number) => void;
  setQuery: (query: string) => void;
  setSort: (view: ViewRoute, sort: SortKey) => void;
  /** How far each list was scrolled, in px; a view with no entry starts at the top. */
  /** True once the saved view, sorts and scroll positions have been applied (or could not be read). */
  prefsLoaded: boolean;
  markPrefsLoaded: () => void;
  scrolls: Partial<Record<ViewRoute, number>>;
  setScroll: (view: ViewRoute, top: number) => void;
  /** The visible toast, or null. */
  toast: ToastMessage | null;
  toggleQueue: () => void;
  closeQueue: () => void;
  showToast: (message: string) => void;
  clearToast: () => void;
}

export interface NavItem {
  id: NavViewId;
  label: string;
  icon: IconName;
}

export interface NowPlayingLinkProps {
  text: string;
  className: string;
  onOpen: () => void;
}
