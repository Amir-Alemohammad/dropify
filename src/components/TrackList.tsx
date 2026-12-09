import { useCallback, useRef } from "react";

import { TRACK_LIST_LABELS } from "../constants/labels";
import { VIRTUALIZE_ABOVE } from "../constants/views";
import { usePlayerStore } from "../state/usePlayerStore";
import type { RenderRow, TrackListProps } from "../types/trackList";
import { TrackListHead } from "./TrackListHead";
import { TrackRow } from "./TrackRow";
import { VirtualRows } from "./VirtualRows";

/** The scrolling list of rows; above `VIRTUALIZE_ABOVE` tracks only the visible window is drawn. */
export function TrackList({ tracks, onPlay, onOpenArtist }: TrackListProps) {
  const scrollRef = useRef<HTMLDivElement>(null);
  // Only these two fields: the position event arrives about 4 times a second and must not redraw the list.
  const currentId = usePlayerStore((state) => state.player.current);
  const playing = usePlayerStore((state) => state.player.playing);

  const renderRow: RenderRow = useCallback(
    (track, index) => (
      <TrackRow
        key={track.id}
        track={track}
        index={index}
        current={track.id === currentId}
        playing={playing && track.id === currentId}
        onPlay={onPlay}
        onOpenArtist={onOpenArtist}
      />
    ),
    [currentId, playing, onPlay, onOpenArtist],
  );

  return (
    <div className="list-wrap" ref={scrollRef} role="region" aria-label={TRACK_LIST_LABELS.list}>
      <TrackListHead />
      {tracks.length > VIRTUALIZE_ABOVE ? (
        <VirtualRows tracks={tracks} scrollRef={scrollRef} renderRow={renderRow} />
      ) : (
        tracks.map(renderRow)
      )}
    </div>
  );
}
