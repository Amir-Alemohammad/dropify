import { Icon } from "../components/Icon";
import { IconButton } from "../components/IconButton";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { useUiStore } from "../state/useUiStore";

export function PlayerBar() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const toggleQueue = useUiStore((state) => state.toggleQueue);

  return (
    <footer className="player" aria-label="Player">
      <p className="np t-secondary">Nothing playing</p>
      <div className="ctrl-row">
        <IconButton icon="shuffle" label="Shuffle" />
        <IconButton icon="previous" label="Previous" />
        <button type="button" className="play-btn" aria-label="Play">
          <Icon name="play" />
        </button>
        <IconButton icon="next" label="Next" />
        <IconButton icon="repeat" label="Repeat" />
      </div>
      <div className="right-ctrls">
        <IconButton
          icon="queue"
          label="Show queue"
          aria-expanded={queueOpen}
          aria-controls={QUEUE_DRAWER_ID}
          onClick={toggleQueue}
        />
        <Icon name="volume" />
        <input
          type="range"
          className="vol"
          min={0}
          max={100}
          defaultValue={70}
          aria-label="Volume"
        />
      </div>
    </footer>
  );
}
