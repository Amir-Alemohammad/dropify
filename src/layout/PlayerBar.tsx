import { Icon } from "../components/Icon";
import { useUiStore } from "../state/useUiStore";

export function PlayerBar() {
  const toggleQueue = useUiStore((state) => state.toggleQueue);

  return (
    <footer className="player" aria-label="Player">
      <p className="np t-secondary">Nothing playing</p>
      <div className="ctrl-row">
        <button type="button" className="icon-btn" aria-label="Shuffle">
          <Icon name="shuffle" />
        </button>
        <button type="button" className="icon-btn" aria-label="Previous">
          <Icon name="previous" />
        </button>
        <button type="button" className="play-btn" aria-label="Play">
          <Icon name="play" />
        </button>
        <button type="button" className="icon-btn" aria-label="Next">
          <Icon name="next" />
        </button>
        <button type="button" className="icon-btn" aria-label="Repeat">
          <Icon name="repeat" />
        </button>
      </div>
      <div className="right-ctrls">
        <button type="button" className="icon-btn" aria-label="Show queue" onClick={toggleQueue}>
          <Icon name="queue" />
        </button>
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
