import { Icon } from "../components/Icon";
import { IconButton } from "../components/IconButton";
import { PLAYER_LABELS } from "../constants/labels";
import { usePlayToggle } from "../hooks/usePlayToggle";
import { usePlayerStore } from "../state/usePlayerStore";

const onClass = (on: boolean) => (on ? "is-on" : undefined);

/** Shuffle, previous, the round play/pause button, next and repeat. */
export function TransportControls() {
  const playing = usePlayerStore((state) => state.player.playing);
  const shuffle = usePlayerStore((state) => state.player.shuffle);
  const repeat = usePlayerStore((state) => state.player.repeat);
  const setShuffle = usePlayerStore((state) => state.setShuffle);
  const previous = usePlayerStore((state) => state.previous);
  const next = usePlayerStore((state) => state.next);
  const cycleRepeat = usePlayerStore((state) => state.cycleRepeat);
  const togglePlay = usePlayToggle();

  return (
    <div className="ctrl-row">
      <IconButton
        icon="shuffle"
        label="Shuffle"
        className={onClass(shuffle)}
        aria-pressed={shuffle}
        onClick={() => void setShuffle(!shuffle)}
      />
      <IconButton icon="previous" label="Previous" onClick={() => void previous()} />
      <button
        type="button"
        className="play-btn"
        aria-label={playing ? "Pause" : "Play"}
        onClick={togglePlay}
      >
        <Icon name={playing ? "pause" : "play"} />
      </button>
      <IconButton icon="next" label="Next" onClick={() => void next()} />
      <button
        type="button"
        className={`icon-btn repeat-btn ${onClass(repeat !== "Off") ?? ""}`.trim()}
        aria-label="Repeat"
        aria-pressed={repeat !== "Off"}
        onClick={() => void cycleRepeat()}
      >
        <Icon name="repeat" />
        {repeat === "One" && (
          <span className="repeat-btn__mark" aria-hidden="true">
            {PLAYER_LABELS.repeatOneMark}
          </span>
        )}
      </button>
    </div>
  );
}
