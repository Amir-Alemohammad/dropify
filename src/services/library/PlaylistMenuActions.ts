import { PLAYLIST_LABELS } from "../../constants/labels";
import { useUiStore } from "../../state/useUiStore";
import type { Playlist } from "../../types/generated/Playlist";
import type { TrackId } from "../../types/generated/TrackId";
import { errorMessage } from "../../utils/errorMessage";
import { PlaylistService } from "../PlaylistService";
import { MenuActionRunner } from "./MenuActionRunner";

/** What the track menu does to playlists: add tracks (with the duplicate rules of FR-007-4) and remove them. */
export class PlaylistMenuActions {
  /** Only a single track is asked about; several tracks skip the ones the playlist has (and say how many). */
  static needsConfirmation(playlist: Playlist, ids: readonly TrackId[]): boolean {
    return ids.length === 1 && playlist.track_ids.includes(ids[0]);
  }

  /** Adds the tracks and toasts what happened; a failure becomes a toast too. */
  static add(
    playlist: Pick<Playlist, "id" | "name">,
    ids: readonly TrackId[],
    allowDuplicates: boolean,
  ): Promise<boolean> {
    return MenuActionRunner.run(async () => {
      const result = await PlaylistService.add(playlist.id, ids, allowDuplicates);
      useUiStore
        .getState()
        .showToast(PLAYLIST_LABELS.added(result.added, playlist.name, result.skipped_duplicates));
    });
  }

  /** Highest index first, so removing one track does not move the index of the next. */
  static remove(playlistId: number, indexes: readonly number[]): Promise<boolean> {
    const descending = [...indexes].sort((a, b) => b - a);
    let done = 0;
    return MenuActionRunner.run(async () => {
      try {
        for (const index of descending) {
          await PlaylistService.removeAt(playlistId, index);
          done += 1;
        }
      } catch (failure) {
        if (done > 0) {
          throw new Error(
            `${PLAYLIST_LABELS.removedSome(done, descending.length)}: ${errorMessage(failure)}`,
          );
        }
        throw failure;
      }
      if (descending.length > 1) {
        useUiStore.getState().showToast(PLAYLIST_LABELS.removed(done));
      }
    });
  }
}
