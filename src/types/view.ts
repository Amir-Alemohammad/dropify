import type { TrackId } from "./generated/TrackId";

export type ViewId = "all" | "recent" | "liked" | "needsTags" | "artist" | "playlist";

/** A view that lists tracks. */
export type TrackViewId = ViewId;

/** Where the user is: a track view, the grid of artists, or the settings screen. */
export type ViewRoute = TrackViewId | "artists" | "settings";

/** A route that lists library items (everything but the settings screen). */
export type ListRoute = Exclude<ViewRoute, "settings">;

/** What a library view shows. A playlist view is given its tracks in playlist order. */
export type ViewSpec =
  | { id: "all" }
  | { id: "recent" }
  | { id: "liked" }
  | { id: "needsTags" }
  | { id: "artist"; artist: string }
  | { id: "playlist"; trackIds: readonly TrackId[] };

/** What a parameterised view is about: its artist, or its playlist's tracks in playlist order. */
export interface ViewSubject {
  artist?: string | null;
  playlistTrackIds?: readonly TrackId[];
}

export type SortKey =
  "added" | "title" | "artist" | "duration" | "playCount" | "liked" | "position";

/** Milliseconds since the epoch; injected so tests control "now". */
export type Clock = () => number;

export interface ArtistEntry {
  /** The most common original spelling in the group. */
  name: string;
  count: number;
}

export interface ArtistGrouping {
  artists: ArtistEntry[];
  /** Tracks with no artist. */
  unknownCount: number;
}

/** Tracks of one artist after normalization, with how often each spelling occurs. */
export interface ArtistGroup {
  spellings: Map<string, number>;
  count: number;
}

/** A track's normalized text keys; each is filled in the first time it is asked for. */
export interface TextKeys {
  title?: string;
  /** Empty when the track has no artist. */
  artist?: string;
}

/** A view with its own sidebar item; the Artist view sits under Artists. */
export type NavViewId = Exclude<ListRoute, "artist" | "playlist">;

/** The count shown beside each sidebar view. */
export type NavCountTable = Record<NavViewId, number>;

/** A number in [0, 1); injected so tests choose the "random" row. */
export type RandomSource = () => number;
