import type { Track } from "../types/generated/Track";

/** The title shown for a track: its display title, or the raw file name when it has none. */
export function displayTitle(track: Track): string {
  return track.title ?? track.file_name;
}
