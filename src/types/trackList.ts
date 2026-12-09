import type { ReactNode, RefObject } from "react";

import type { Track } from "./generated/Track";
import type { ViewRoute } from "./view";

export interface TrackActions {
  onPlay: (track: Track) => void;
  onOpenArtist: (artist: string) => void;
}

export interface TrackRowProps extends TrackActions {
  track: Track;
  /** Zero-based position in the shown list. */
  index: number;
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
