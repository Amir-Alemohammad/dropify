import { PLAYLISTS_CHANGED } from "../constants/events";
import type { AddResult } from "../types/generated/AddResult";
import type { Playlist } from "../types/generated/Playlist";
import type { Track } from "../types/generated/Track";
import type { TrackId } from "../types/generated/TrackId";
import { TauriBridge } from "./TauriBridge";

/** Commands and events of playlists and likes (spec 007). Indexes count present tracks only. */
export class PlaylistService {
  /** Flips the like of a track; the core announces the updated track on `library:changed`. */
  static toggleLike(id: TrackId): Promise<Track> {
    return TauriBridge.invoke<Track>("toggle_like", { id });
  }

  static list(): Promise<Playlist[]> {
    return TauriBridge.invoke<Playlist[]>("list_playlists");
  }

  static create(name: string): Promise<Playlist> {
    return TauriBridge.invoke<Playlist>("create_playlist", { name });
  }

  static rename(id: number, name: string): Promise<Playlist> {
    return TauriBridge.invoke<Playlist>("rename_playlist", { id, name });
  }

  static delete(id: number): Promise<void> {
    return TauriBridge.invoke<void>("delete_playlist", { id });
  }

  static add(
    playlistId: number,
    ids: readonly TrackId[],
    allowDuplicates: boolean,
  ): Promise<AddResult> {
    return TauriBridge.invoke<AddResult>("add_to_playlist", {
      playlist_id: playlistId,
      ids,
      allow_duplicates: allowDuplicates,
    });
  }

  static removeAt(playlistId: number, index: number): Promise<Playlist> {
    return TauriBridge.invoke<Playlist>("remove_from_playlist", {
      playlist_id: playlistId,
      index,
    });
  }

  static moveItem(playlistId: number, from: number, to: number): Promise<Playlist> {
    return TauriBridge.invoke<Playlist>("move_in_playlist", { playlist_id: playlistId, from, to });
  }

  static movePlaylist(from: number, to: number): Promise<Playlist> {
    return TauriBridge.invoke<Playlist>("move_playlist", { from, to });
  }

  static onChanged(handler: (playlists: Playlist[]) => void): Promise<() => void> {
    return TauriBridge.listen<Playlist[]>(PLAYLISTS_CHANGED, handler);
  }
}
