import type { Track } from "./generated/Track";
import type { TrackId } from "./generated/TrackId";

export type ViewId = "all" | "recent" | "liked" | "needsTags" | "artist" | "playlist";

/** What a library view shows. Playlist ids are passed in until spec 007 owns playlists. */
export type ViewSpec =
  | { id: "all" }
  | { id: "recent" }
  | { id: "liked" }
  | { id: "needsTags" }
  | { id: "artist"; artist: string }
  | { id: "playlist"; trackIds: readonly TrackId[] };

export type SortKey = "added" | "title" | "artist" | "duration" | "playCount";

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

/** A track with its normalized sort keys, computed once per sort. */
export interface KeyedTrack {
  track: Track;
  title: string;
  /** Empty when the track has no artist. */
  artist: string;
}
