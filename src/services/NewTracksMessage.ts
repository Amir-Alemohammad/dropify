import { NEW_TRACKS_LABELS } from "../constants/labels";
import type { Track } from "../types/generated/Track";
import { displayTitle } from "../utils/displayTitle";

/** The toast text for a group of new downloads (FR-004-6). */
export class NewTracksMessage {
  static build(tracks: Track[]): string {
    return tracks.length === 1
      ? NewTracksMessage.single(tracks[0])
      : NEW_TRACKS_LABELS.many(tracks.length);
  }

  private static single(track: Track): string {
    if (track.needs_tags) {
      return NEW_TRACKS_LABELS.oneNeedsName(track.file_name);
    }
    return track.artist
      ? NEW_TRACKS_LABELS.oneWithArtist(displayTitle(track), track.artist)
      : NEW_TRACKS_LABELS.one(displayTitle(track));
  }
}
