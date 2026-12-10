import type { ReactNode, RefCallback, RefObject } from "react";

import type { PlayContext } from "./generated/PlayContext";
import type { Track } from "./generated/Track";
import type { MenuOrigin } from "./menu";
import type { RowHandleProps, RowProps } from "./queue";
import type { ClickModifiers } from "./selection";
import type { ArtistEntry, ListRoute, SortKey, ViewRoute } from "./view";

export interface TrackActions {
  onPlay: (track: Track) => void;
  onOpenArtist: (artist: string) => void;
}

/** What a row reports besides playing: selection, its menu and focus (FR-006-6, FR-006-7). */
export interface RowActions {
  onSelect: (track: Track, modifiers: ClickModifiers) => void;
  /** `index` is the row's place in the shown list; it tells apart two rows of the same track. */
  onOpenMenu: (track: Track, origin: MenuOrigin, index: number) => void;
  onFocusRow: (index: number) => void;
}

/** What a row needs to be reordered: its own props, and the grip it is dragged by. */
export interface RowReorderProps {
  rowProps: RowProps;
  handleProps: RowHandleProps;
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
  /** Set only where the owner can reorder the rows (a playlist). */
  reorder?: RowReorderProps;
  /** Set on the roving row so a keyboard move can give it focus once it is drawn. */
  focusRef?: RefCallback<HTMLDivElement>;
  /** This is the track the player has loaded. */
  current: boolean;
  playing: boolean;
}

export interface TrackListProps extends TrackActions {
  tracks: readonly Track[];
  /** Set when the rows are a playlist's entries; they can then be reordered (unless a search narrows them). */
  playlistId?: number;
}

/** Draws the row for a track at a position; shared by the plain and the virtual list. */
export type RenderRow = (track: Track, index: number) => ReactNode;

export interface VirtualRowsProps {
  tracks: readonly Track[];
  /** One stable key per row, in the same order as `tracks`. */
  rowKeys: readonly string[];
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
  route: ListRoute;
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
  /** The track is the one playing now: its "New" badge is hidden. */
  current: boolean;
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
