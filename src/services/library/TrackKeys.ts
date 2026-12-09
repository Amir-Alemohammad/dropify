import type { Track } from "../../types/generated/Track";
import type { TextKeys } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";

/**
 * Normalized title and artist of a track, computed on first use and kept for as long as the
 * track object lives. A library change replaces only the tracks that changed, so a keystroke
 * (sort, artist filter) never normalizes the same text twice (AC-006-7).
 */
export class TrackKeys {
  private static readonly cache = new WeakMap<Track, TextKeys>();

  /** The title, or the file name when there is none. */
  static title(track: Track): string {
    const keys = TrackKeys.keysOf(track);
    keys.title ??= TextNormalizer.normalize(track.title ?? track.file_name);
    return keys.title;
  }

  /** Empty when the track has no artist. */
  static artist(track: Track): string {
    const keys = TrackKeys.keysOf(track);
    keys.artist ??= TextNormalizer.normalize(track.artist ?? "");
    return keys.artist;
  }

  private static keysOf(track: Track): TextKeys {
    let keys = TrackKeys.cache.get(track);
    if (!keys) {
      keys = {};
      TrackKeys.cache.set(track, keys);
    }
    return keys;
  }
}
