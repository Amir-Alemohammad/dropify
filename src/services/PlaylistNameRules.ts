import { PLAYLIST_NAME_MAX_CHARS } from "../constants/playlists";

/** What a playlist name may be; the core checks the same rule and has the last word. */
export class PlaylistNameRules {
  /** The name as the core stores it. */
  static clean(raw: string): string {
    return raw.trim();
  }

  /** Counted in characters, not UTF-16 units or bytes, so Persian and emoji names count fairly. */
  static isValid(raw: string): boolean {
    const length = [...PlaylistNameRules.clean(raw)].length;
    return length >= 1 && length <= PLAYLIST_NAME_MAX_CHARS;
  }
}
