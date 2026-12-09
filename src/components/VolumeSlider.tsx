import { useEffect, useRef } from "react";

import { PLAYER_LABELS } from "../constants/labels";
import { VOLUME_MAX, VOLUME_MIN, VOLUME_STEP } from "../constants/player";
import { WheelStepper } from "../services/WheelStepper";
import { usePlayerStore } from "../state/usePlayerStore";
import { clampVolume } from "../utils/clampVolume";
import { Icon } from "./Icon";

/** Mute toggle plus a 0-100 slider; the mouse wheel over the slider moves it by 5 per notch of travel (FR-008-4). */
export function VolumeSlider() {
  const volume = usePlayerStore((state) => state.player.volume);
  const pendingVolume = usePlayerStore((state) => state.pendingVolume);
  const muted = usePlayerStore((state) => state.player.muted);
  const setVolume = usePlayerStore((state) => state.setVolume);
  const toggleMute = usePlayerStore((state) => state.toggleMute);
  const slider = useRef<HTMLInputElement>(null);

  // A native listener: React's wheel handler is passive, so it could not stop the page from scrolling.
  useEffect(() => {
    const element = slider.current;
    const stepper = new WheelStepper();
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      const direction = stepper.feed(event.deltaY, event.deltaMode);
      if (direction === 0) {
        return;
      }
      const requested = usePlayerStore.getState().requestedVolume();
      void setVolume(clampVolume(requested + direction * VOLUME_STEP));
    };
    element?.addEventListener("wheel", onWheel, { passive: false });
    return () => element?.removeEventListener("wheel", onWheel);
  }, [setVolume]);

  return (
    <>
      <button
        type="button"
        className={muted ? "icon-btn vol-btn is-muted" : "icon-btn vol-btn"}
        aria-label={muted ? PLAYER_LABELS.unmute : PLAYER_LABELS.mute}
        aria-pressed={muted}
        onClick={() => void toggleMute()}
      >
        <Icon name="volume" />
      </button>
      <input
        ref={slider}
        type="range"
        className="vol"
        min={VOLUME_MIN}
        max={VOLUME_MAX}
        value={pendingVolume ?? (muted ? 0 : volume)}
        aria-label={PLAYER_LABELS.volume}
        onChange={(event) => void setVolume(Number(event.target.value))}
      />
    </>
  );
}
