import { usePlaylistStore } from "../state/usePlaylistStore";
import { useUiStore } from "../state/useUiStore";
import type { Playlist } from "../types/generated/Playlist";

/** The playlist the open view shows; undefined in any other view, or when it is gone. */
export function useOpenPlaylist(): Playlist | undefined {
  const view = useUiStore((state) => state.view);
  const playlistId = useUiStore((state) => state.playlistId);
  return usePlaylistStore((state) =>
    view === "playlist"
      ? state.playlists.find((playlist) => playlist.id === playlistId)
      : undefined,
  );
}
