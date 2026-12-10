import { TRACK_ROW_LABELS } from "../constants/labels";
import type { TrackTitleCellProps } from "../types/trackList";
import { displayTitle } from "../utils/displayTitle";
import { BidiText } from "./BidiText";
import { Badge } from "./Badge";

/** Display title with its badges (no "New" while the track is playing, AC-004-6), and the raw file name in small grey type under it (FR-006-3, FR-006-4). */
export function TrackTitleCell({ track, current }: TrackTitleCellProps) {
  const title = displayTitle(track);
  return (
    <div className="t-main">
      <div className="t-title">
        <BidiText text={title} tooltip={title} />
        {track.is_new && !current && <Badge kind="new" label={TRACK_ROW_LABELS.new} />}
        {track.needs_tags && <Badge kind="tags" label={TRACK_ROW_LABELS.needsTags} />}
        {track.last_error && (
          <Badge kind="error" label={TRACK_ROW_LABELS.error} tooltip={track.last_error} />
        )}
      </div>
      <BidiText className="t-file num" text={track.file_name} tooltip={track.file_name} />
    </div>
  );
}
