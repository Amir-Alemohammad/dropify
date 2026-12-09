import { Icon } from "../components/Icon";
import { IconButton } from "../components/IconButton";
import { PLAYER_LABELS } from "../constants/labels";
import { PlayToggler } from "../services/PlayToggler";
import { usePlayerStore } from "../state/usePlayerStore";

/** Shuffle, previous, the round play/pause button, next and repeat. */
export function TransportControls() {
  const playing = usePlayerStore((state) => state.player.playing);
  const shuffle = usePlayerStore((state) => state.player.shuffle);
  const repeat = usePlayerStore((state) => state.player.repeat);
  const setShuffle = usePlayerStore((state) => state.setShuffle);
  const previous = usePlayerStore((state) => state.previous);
  const next = usePlayerStore((state) => state.next);
  const cycleRepeat = usePlayerStore((state) => state.cycleRepeat);

  return (
    <div className="ctrl-row">
      <IconButton
        icon="shuffle"
        label={PLAYER_LABELS.shuffle}
        active={shuffle}
        aria-pressed={shuffle}
        onClick={() => void setShuffle(!shuffle)}
      />
      <IconButton icon="previous" label={PLAYER_LABELS.previous} onClick={() => void previous()} />
      <button
        type="button"
        className="play-btn"
        aria-label={playing ? PLAYER_LABELS.pause : PLAYER_LABELS.play}
        onClick={() => PlayToggler.toggle()}
      >
        <Icon name={playing ? "pause" : "play"} />
      </button>
      <IconButton icon="next" label={PLAYER_LABELS.next} onClick={() => void next()} />
      {/* The mode is in the name, so a screen reader tells Off, All and One apart. */}
      <IconButton
        icon="repeat"
        className="repeat-btn"
        label={PLAYER_LABELS.repeat[repeat]}
        active={repeat !== "Off"}
        onClick={() => void cycleRepeat()}
      >
        {repeat === "One" && (
          <span className="repeat-btn__mark" aria-hidden="true">
            {PLAYER_LABELS.repeatOneMark}
          </span>
        )}
      </IconButton>
    </div>
  );
}
