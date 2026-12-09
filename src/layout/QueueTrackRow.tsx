import type { ReactNode } from "react";

import { BidiText } from "../components/BidiText";
import { Cover } from "../components/Cover";
import { QUEUE_LABELS } from "../constants/labels";
import { useLibraryStore } from "../state/useLibraryStore";
import type { TrackId } from "../types/generated/TrackId";

interface QueueTrackRowProps {
  id: TrackId;
  /** Makes the row a button that plays this entry; without it the row only shows. */
  onPlay?: () => void;
  /** Extra controls after the track, such as the remove button. */
  trailing?: ReactNode;
}

/** One queue entry: cover, title, artist. A track missing from the library shows a plain fallback. */
export function QueueTrackRow({ id, onPlay, trailing }: QueueTrackRowProps) {
  const track = useLibraryStore((state) => state.tracksById[id]);
  const title = track ? (track.title ?? track.file_name) : QUEUE_LABELS.unknownTrack;
  const artist = track?.artist ?? "";

  const body = (
    <>
      <Cover coverPath={track?.cover_path ?? undefined} label={artist || title} size="sm" />
      <span className="queue-row__text">
        <BidiText as="span" className="queue-row__title" text={title} tooltip={title} />
        {artist && (
          <BidiText as="span" className="queue-row__artist" text={artist} tooltip={artist} />
        )}
      </span>
    </>
  );

  return (
    <>
      {onPlay ? (
        <button type="button" className="queue-row__main" onClick={onPlay}>
          {body}
        </button>
      ) : (
        <div className="queue-row__main">{body}</div>
      )}
      {trailing}
    </>
  );
}
