import type { Track } from "../../../types/generated/Track";

export const NOW_MS = Date.UTC(2026, 11, 9);
export const DAY_S = 86_400;
export const NOW_S = NOW_MS / 1000;

export function makeTrack(id: number, overrides: Partial<Track> = {}): Track {
  return {
    id,
    rel_path: `t${id}.mp3`,
    file_name: `t${id}.mp3`,
    format: "Mp3",
    duration_ms: 1000,
    title: `Title ${id}`,
    title_source: "Tags",
    artist: `Artist ${id}`,
    artist_source: "Tags",
    album: null,
    cover_path: null,
    first_seen_at: NOW_S,
    is_new: false,
    needs_tags: false,
    liked: false,
    liked_at: null,
    play_count: 0,
    last_error: null,
    ...overrides,
  };
}

/** 20 tracks: 8 recent, 12 old; 4 need tags; 3 liked; 5 by "Sara Vahdat" spelled three ways. */
export function twentyTracks(): Track[] {
  return Array.from({ length: 20 }, (_, index) => {
    const id = index + 1;
    return makeTrack(id, {
      first_seen_at: NOW_S - (id <= 8 ? id : 40 + id) * DAY_S,
      needs_tags: id % 5 === 0,
      liked: id % 7 === 0,
      liked_at: id % 7 === 0 ? NOW_S - id : null,
      artist: ARTISTS[index],
    });
  });
}

const ARTISTS: (string | null)[] = [
  "Sara Vahdat",
  "sara  vahdat",
  "Sara Vahdat",
  "Sara Vahdat",
  "SARA VAHDAT",
  "Shadmehr",
  "Shadmehr",
  null,
  "Googoosh",
  "Googoosh",
  "Ario",
  "Ario",
  "Ario",
  null,
  "Hayedeh",
  "Hayedeh",
  "Hayedeh",
  "Hayedeh",
  "Mohsen Yeganeh",
  "Mohsen Yeganeh",
];
