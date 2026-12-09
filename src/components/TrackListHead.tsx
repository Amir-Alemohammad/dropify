import { TRACK_LIST_LABELS } from "../constants/labels";

/** Column titles above the rows; they stay in sight while the list scrolls. */
export function TrackListHead() {
  return (
    <div className="row th" aria-hidden="true">
      <span className="idx">{TRACK_LIST_LABELS.number}</span>
      <span />
      <span>{TRACK_LIST_LABELS.title}</span>
      <span>{TRACK_LIST_LABELS.artist}</span>
      <span className="t-date">{TRACK_LIST_LABELS.added}</span>
      <span className="t-dur">{TRACK_LIST_LABELS.duration}</span>
      <span />
    </div>
  );
}
