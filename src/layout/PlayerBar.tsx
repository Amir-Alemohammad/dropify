import { Icon } from "../components/Icon";
import { IconButton } from "../components/IconButton";
import { SeekBar } from "../components/SeekBar";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { useUiStore } from "../state/useUiStore";
import { NowPlaying } from "./NowPlaying";
import { TransportControls } from "./TransportControls";

export function PlayerBar() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const toggleQueue = useUiStore((state) => state.toggleQueue);

  return (
    <footer className="player" aria-label="Player">
      <NowPlaying />
      <div className="ctrl">
        <TransportControls />
        <SeekBar />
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
        {/* Spec-001 stub; Task 3 replaces it with the VolumeSlider. */}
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
