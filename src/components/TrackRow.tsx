import { type MouseEvent, memo } from "react";

import { TRACK_ROW_LABELS } from "../constants/labels";
import { ClickModifierReader } from "../services/library/ClickModifierReader";
import { MenuOrigins } from "../services/library/MenuOrigins";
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
  setSize,
  current,
  playing,
  selected,
  tabbable,
  menuOpen,
  focusRef,
  onPlay,
  onOpenArtist,
  onSelect,
  onOpenMenu,
  onFocusRow,
}: TrackRowProps) {
  const title = displayTitle(track);
  const classes = ["row", "track", current ? "is-current" : "", selected ? "is-selected" : ""];

  function onClick(event: MouseEvent<HTMLDivElement>) {
    const modifiers = ClickModifierReader.from(event);
    onSelect(track, modifiers);
    if (!modifiers.toggle && !modifiers.range) {
      onPlay(track);
    }
  }

  return (
    <div
      ref={focusRef}
      className={classes.filter(Boolean).join(" ")}
      role="option"
      aria-selected={selected}
      aria-current={current ? "true" : undefined}
      aria-posinset={index + 1}
      aria-setsize={setSize}
      tabIndex={tabbable ? 0 : -1}
      data-track-id={track.id}
      onClick={onClick}
      onFocus={() => onFocusRow(track.id)}
      onContextMenu={(event) => {
        event.preventDefault();
        onOpenMenu(track, MenuOrigins.atPointer(event));
      }}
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
        <IconButton
          icon="more"
          label={TRACK_ROW_LABELS.more}
          className="more"
          tabIndex={-1}
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          onClick={(event) => onOpenMenu(track, MenuOrigins.belowButton(event.currentTarget))}
        />
      </span>
    </div>
  );
});
