import type { ReactNode, RefCallback, RefObject } from "react";

import type { PlayContext } from "./generated/PlayContext";
import type { Track } from "./generated/Track";
import type { TrackId } from "./generated/TrackId";
import type { MenuOrigin } from "./menu";
import type { ClickModifiers } from "./selection";
import type { ArtistEntry, SortKey, ViewRoute } from "./view";

export interface TrackActions {
  onPlay: (track: Track) => void;
  onOpenArtist: (artist: string) => void;
}

/** What a row reports besides playing: selection, its menu and focus (FR-006-6, FR-006-7). */
export interface RowActions {
  onSelect: (track: Track, modifiers: ClickModifiers) => void;
  onOpenMenu: (track: Track, origin: MenuOrigin) => void;
  onFocusRow: (id: TrackId) => void;
}

export interface TrackRowProps extends TrackActions, RowActions {
  track: Track;
  /** Zero-based position in the shown list. */
  index: number;
  /** How many rows the list has, for screen readers. */
  setSize: number;
  selected: boolean;
  /** The one row that Tab reaches (roving tabindex). */
  tabbable: boolean;
  /** This row's menu is open. */
  menuOpen: boolean;
  /** Set on the roving row so a keyboard move can give it focus once it is drawn. */
  focusRef?: RefCallback<HTMLDivElement>;
  /** This is the track the player has loaded. */
  current: boolean;
  playing: boolean;
}

export interface TrackListProps extends TrackActions {
  tracks: readonly Track[];
}

/** Draws the row for a track at a position; shared by the plain and the virtual list. */
export type RenderRow = (track: Track, index: number) => ReactNode;

export interface VirtualRowsProps {
  tracks: readonly Track[];
  /** Position of the row that keyboard focus moved to; it is scrolled into view. */
  activeIndex: number;
  /** Row to scroll into view after a keyboard move; null leaves the scroll alone. */
  scrollTarget: number | null;
  /** Row the player bar asked to show; it is centred in the view. Null when there is no request. */
  revealIndex: number | null;
  scrollRef: RefObject<HTMLDivElement | null>;
  renderRow: RenderRow;
}

export type BadgeKind = "new" | "tags" | "error";

export interface BadgeProps {
  kind: BadgeKind;
  label: string;
  tooltip?: string;
}

export interface ViewHeaderProps {
  route: ViewRoute;
  /** Shown when the view's title is not fixed, such as an artist's name. */
  title?: string;
  subtitle: string;
  /** Buttons beside the title. */
  actions?: ReactNode;
  /** Whether the view has a sort to choose. */
  sortable?: boolean;
}

export interface EmptyStateProps {
  route: ViewRoute;
  query: string;
}

/** A column header that sorts the list when it is chosen. */
export interface HeadColumn {
  sort: SortKey;
  label: string;
  /** The `aria-sort` value while this column is the active sort. */
  ariaSort: "ascending" | "descending";
  className?: string;
}

export interface SortHeaderProps {
  column: HeadColumn;
  active: boolean;
  onSort: (sort: SortKey) => void;
}

export interface ArtistGridProps {
  artists: readonly ArtistEntry[];
  onOpen: (artist: string) => void;
}

export interface TrackArtistCellProps {
  artist: string | null;
  onOpenArtist: (artist: string) => void;
}

export interface TrackIndexCellProps {
  /** Zero-based position. */
  index: number;
  current: boolean;
  playing: boolean;
}

export interface TrackTitleCellProps {
  track: Track;
}

export interface EqualizerBarsProps {
  playing: boolean;
}

export interface ViewPlayButtonsProps {
  context: PlayContext;
}

export interface SortSelectProps {
  route: ViewRoute;
}

export interface LikeButtonProps {
  track: Track;
  /** Accessible name; the pressed state says whether it is liked. */
  label: string;
  className?: string;
  tabIndex?: number;
}
