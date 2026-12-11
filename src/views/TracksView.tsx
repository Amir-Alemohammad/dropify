import { useCallback, useEffect, useMemo } from "react";

import { EmptyState } from "../components/EmptyState";
import { TrackDialogHost } from "../components/TrackDialogHost";
import { TrackList } from "../components/TrackList";
import { ViewPlayButtons } from "../components/ViewPlayButtons";
import { VIEW_HEADER_LABELS } from "../constants/labels";
import { useOpenPlaylist } from "../hooks/useOpenPlaylist";
import { useUnsearchedTracks, useVisibleTracks } from "../hooks/useVisibleTracks";
import { ViewHeader } from "../layout/ViewHeader";
import { SortPolicy } from "../services/library/SortPolicy";
import { ViewContextBuilder } from "../services/library/ViewContextBuilder";
import { ViewPlayback } from "../services/ViewPlayback";
import { useSelectionStore } from "../state/useSelectionStore";
import { useUiStore } from "../state/useUiStore";
import type { Track } from "../types/generated/Track";
import type { TracksViewProps } from "../types/viewComponents";
import { formatTotalTime } from "../utils/formatTotalTime";
import { PlaylistHeaderActions } from "./PlaylistHeaderActions";

/** A list of tracks: All tracks, Recently added, Liked, Needs tags, one artist or one playlist. */
export function TracksView({ view }: TracksViewProps) {
  const artist = useUiStore((state) => state.artist);
  const query = useUiStore((state) => state.query);
  const openArtist = useUiStore((state) => state.openArtist);
  const tracks = useVisibleTracks(view);
  const unsearched = useUnsearchedTracks(view);
  const playlist = useOpenPlaylist();
  const playlistId = useUiStore((state) => state.playlistId);

  // Built from the list the owner sees, so a later sort or search cannot change what plays.
  const context = useMemo(
    () => ViewContextBuilder.build(view, artist, query, tracks, unsearched, playlist),
    [view, artist, query, tracks, unsearched, playlist],
  );
  const playTrack = useCallback(
    (track: Track) => void ViewPlayback.clickTrack(context, track.id),
    [context],
  );

  // A selection belongs to the view it was made in.
  useEffect(() => useSelectionStore.getState().clear(), [view, artist, playlistId]);

  const viewTitle = view === "artist" ? (artist ?? undefined) : playlist?.name;
  // A playlist that is gone (deleted elsewhere) leaves nothing to show.
  useEffect(() => {
    if (view === "playlist" && !playlist) {
      useUiStore.getState().showView("all");
    }
  }, [view, playlist]);

  // Row index equals playlist index only while every entry has its track in the library.
  const reorderablePlaylistId =
    playlist && tracks.length === playlist.track_ids.length ? playlist.id : undefined;

  const totalMs = tracks.reduce((sum, track) => sum + track.duration_ms, 0);
  const subtitle = `${VIEW_HEADER_LABELS.trackCount(tracks.length)} · ${formatTotalTime(totalMs)}`;

  return (
    <>
      <ViewHeader
        route={view}
        title={viewTitle}
        subtitle={subtitle}
        actions={
          playlist ? (
            <PlaylistHeaderActions playlist={playlist} context={context} />
          ) : (
            <ViewPlayButtons context={context} />
          )
        }
        sortable={SortPolicy.isSortable(view)}
      />
      {tracks.length === 0 ? (
        <EmptyState route={view} query={query} />
      ) : (
        <TrackList
          tracks={tracks}
          playlistId={reorderablePlaylistId}
          onPlay={playTrack}
          onOpenArtist={openArtist}
        />
      )}
      <TrackDialogHost />
    </>
  );
}
