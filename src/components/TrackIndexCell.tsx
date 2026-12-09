import { EqualizerBars } from "./EqualizerBars";
import { Icon } from "./Icon";

interface TrackIndexCellProps {
  /** Zero-based position. */
  index: number;
  current: boolean;
  playing: boolean;
}

/** The "#" column: the row number, or bars on the current track; a play mark replaces the number on hover. */
export function TrackIndexCell({ index, current, playing }: TrackIndexCellProps) {
  return (
    <span className="idx">
      {current ? <EqualizerBars playing={playing} /> : <span className="n">{index + 1}</span>}
      {!current && (
        <span className="play-hover">
          <Icon name="play" size={14} />
        </span>
      )}
    </span>
  );
}
