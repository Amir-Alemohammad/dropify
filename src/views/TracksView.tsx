import { useCallback, useEffect, useMemo } from "react";

import { EmptyState } from "../components/EmptyState";
import { TrackDialogHost } from "../components/TrackDialogHost";
import { TrackList } from "../components/TrackList";
import { ViewPlayButtons } from "../components/ViewPlayButtons";
import { VIEW_HEADER_LABELS } from "../constants/labels";
import { useVisibleTracks } from "../hooks/useVisibleTracks";
import { ViewHeader } from "../layout/ViewHeader";
import { ViewContextBuilder } from "../services/library/ViewContextBuilder";
import { ViewPlayback } from "../services/ViewPlayback";
import { useSelectionStore } from "../state/useSelectionStore";
import { useUiStore } from "../state/useUiStore";
import type { Track } from "../types/generated/Track";
import type { TracksViewProps } from "../types/viewComponents";
import { formatTotalTime } from "../utils/formatTotalTime";

/** A list of tracks: All tracks, Recently added, Liked, Needs tags or one artist. */
export function TracksView({ view }: TracksViewProps) {
  const artist = useUiStore((state) => state.artist);
  const query = useUiStore((state) => state.query);
  const openArtist = useUiStore((state) => state.openArtist);
  const tracks = useVisibleTracks(view);

  // Built from the list the owner sees, so a later sort or search cannot change what plays.
  const context = useMemo(
    () => ViewContextBuilder.build(view, artist, query, tracks),
    [view, artist, query, tracks],
  );
  const playTrack = useCallback(
    (track: Track) => void ViewPlayback.clickTrack(context, track.id),
    [context],
  );

  // A selection belongs to the view it was made in.
  useEffect(() => useSelectionStore.getState().clear(), [view, artist]);

  const totalMs = tracks.reduce((sum, track) => sum + track.duration_ms, 0);
  const subtitle = `${VIEW_HEADER_LABELS.trackCount(tracks.length)} · ${formatTotalTime(totalMs)}`;

  return (
    <>
      <ViewHeader
        route={view}
        title={view === "artist" ? (artist ?? undefined) : undefined}
        subtitle={subtitle}
        actions={<ViewPlayButtons context={context} />}
        sortable
      />
      {tracks.length === 0 ? (
        <EmptyState route={view} query={query} />
      ) : (
        <TrackList tracks={tracks} onPlay={playTrack} onOpenArtist={openArtist} />
      )}
      <TrackDialogHost />
    </>
  );
}
