import { IconButton } from "../components/IconButton";
import { SeekBar } from "../components/SeekBar";
import { VolumeSlider } from "../components/VolumeSlider";
import { PLAYER_LABELS } from "../constants/labels";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { useUiStore } from "../state/useUiStore";
import { NowPlaying } from "./NowPlaying";
import { TransportControls } from "./TransportControls";

export function PlayerBar() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const toggleQueue = useUiStore((state) => state.toggleQueue);

  return (
    <footer className="player" aria-label={PLAYER_LABELS.bar}>
      <NowPlaying />
      <div className="ctrl">
        <TransportControls />
        <SeekBar />
      </div>
      <div className="right-ctrls">
        <IconButton
          icon="queue"
          label={PLAYER_LABELS.showQueue}
          active={queueOpen}
          aria-expanded={queueOpen}
          aria-controls={QUEUE_DRAWER_ID}
          onClick={toggleQueue}
        />
        <VolumeSlider />
      </div>
    </footer>
  );
}
