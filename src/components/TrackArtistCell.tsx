import { TRACK_ROW_LABELS } from "../constants/labels";
import { BidiText } from "./BidiText";

interface TrackArtistCellProps {
  artist: string | null;
  onOpenArtist: (artist: string) => void;
}

/** The artist as a link to their view; a track with no artist shows a plain note instead. */
export function TrackArtistCell({ artist, onOpenArtist }: TrackArtistCellProps) {
  const name = artist?.trim();
  if (!name) {
    return <span className="t-artist unknown">{TRACK_ROW_LABELS.unknownArtist}</span>;
  }
  return (
    <button
      type="button"
      className="t-artist"
      // Reached through the menu's Go to artist; Tab stays on the one roving row.
      tabIndex={-1}
      onClick={(event) => {
        event.stopPropagation();
        onOpenArtist(name);
      }}
    >
      <BidiText text={name} tooltip={name} />
    </button>
  );
}
