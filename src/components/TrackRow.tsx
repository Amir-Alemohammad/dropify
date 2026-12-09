import { memo } from "react";

import { TRACK_ROW_LABELS } from "../constants/labels";
import type { TrackRowProps } from "../types/trackList";
import { displayTitle } from "../utils/displayTitle";
import { formatAddedDate } from "../utils/formatAddedDate";
import { formatClock } from "../utils/formatClock";
import { Cover } from "./Cover";
import { IconButton } from "./IconButton";
import { TrackArtistCell } from "./TrackArtistCell";
import { TrackIndexCell } from "./TrackIndexCell";
import { TrackTitleCell } from "./TrackTitleCell";

/** One line of the track list (FR-006-3). Clicking it plays it; the inner buttons do not. */
export const TrackRow = memo(function TrackRow({
  track,
  index,
  current,
  playing,
  onPlay,
  onOpenArtist,
}: TrackRowProps) {
  const title = displayTitle(track);
  return (
    <div
      className={current ? "row track is-current" : "row track"}
      data-track-id={track.id}
      onClick={() => onPlay(track)}
    >
      <TrackIndexCell index={index} current={current} playing={playing} />
      <Cover coverPath={track.cover_path ?? undefined} label={track.artist || title} size="md" />
      <TrackTitleCell track={track} />
      <TrackArtistCell artist={track.artist} onOpenArtist={onOpenArtist} />
      <span className="t-date">{formatAddedDate(track.first_seen_at)}</span>
      <span className="t-dur num">{formatClock(track.duration_ms)}</span>
      <span className="t-acts" onClick={(event) => event.stopPropagation()}>
        <IconButton
          icon="heart"
          label={TRACK_ROW_LABELS.like}
          className="heart"
          disabled
          title={TRACK_ROW_LABELS.arrivesWithPlaylists}
        />
        <IconButton icon="more" label={TRACK_ROW_LABELS.more} className="more" />
      </span>
    </div>
  );
});
