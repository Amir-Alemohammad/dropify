import type { KeyboardEvent, PointerEvent } from "react";

import { SEEK_KEY_DIRECTION, SEEK_KEY_FRACTION } from "../constants/player";
import { PLAYER_LABELS } from "../constants/labels";
import { useSeekBar } from "../hooks/useSeekBar";
import { useLibraryStore } from "../state/useLibraryStore";
import { usePlayerStore } from "../state/usePlayerStore";
import { formatClock } from "../utils/formatClock";
import { pointerFraction } from "../utils/pointerFraction";

/** Seek slider with elapsed and total time; drag shows the target and seeks once on release (FR-008-3). */
export function SeekBar() {
  const current = usePlayerStore((state) => state.player.current);
  const positionMs = usePlayerStore((state) => state.player.position_ms);
  const coreDurationMs = usePlayerStore((state) => state.player.duration_ms);
  const trackDurationMs = useLibraryStore((state) =>
    current === null ? 0 : (state.tracksById[current]?.duration_ms ?? 0),
  );
  // The core's length of the decoded file wins over the tag's; the tag fills in until it is known.
  const durationMs = coreDurationMs > 0 ? coreDurationMs : trackDurationMs;
  const seek = useSeekBar(current, durationMs, positionMs);
  const disabled = durationMs <= 0;

  const fractionOf = (event: PointerEvent<HTMLDivElement>): number =>
    pointerFraction(event.currentTarget.getBoundingClientRect(), event.clientX);

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    seek.beginDrag(fractionOf(event));
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    seek.dragTo(fractionOf(event));
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.ctrlKey) {
      return; // Ctrl+Left/Right are the window's previous/next shortcuts.
    }
    const direction = SEEK_KEY_DIRECTION[event.key as keyof typeof SEEK_KEY_DIRECTION];
    const fraction = SEEK_KEY_FRACTION[event.key as keyof typeof SEEK_KEY_FRACTION];
    if (direction !== undefined) {
      event.preventDefault();
      seek.step(direction);
    } else if (fraction !== undefined) {
      event.preventDefault();
      seek.jumpTo(fraction);
    }
  };

  const shownMs = Math.min(seek.shownMs, durationMs);
  const elapsed = formatClock(shownMs);
  const total = formatClock(durationMs);
  const percent = disabled ? 0 : (shownMs / durationMs) * 100;

  return (
    <div className="seek">
      <span className="seek__time num">{elapsed}</span>
      <div
        className="seek__bar"
        role="slider"
        dir="ltr"
        aria-label={PLAYER_LABELS.seek}
        aria-valuemin={0}
        aria-valuemax={Math.floor(durationMs / 1000)}
        aria-valuenow={Math.floor(shownMs / 1000)}
        aria-valuetext={`${elapsed} ${PLAYER_LABELS.seekOf} ${total}`}
        aria-disabled={disabled}
        tabIndex={disabled ? -1 : 0}
        onPointerDown={disabled ? undefined : onPointerDown}
        onPointerMove={disabled ? undefined : onPointerMove}
        onPointerUp={disabled ? undefined : seek.release}
        onPointerCancel={disabled ? undefined : seek.cancelDrag}
        onLostPointerCapture={disabled ? undefined : seek.cancelDrag}
        onKeyDown={disabled ? undefined : onKeyDown}
      >
        <div className="seek__fill" style={{ width: `${percent}%` }} />
        <div className="seek__thumb" style={{ insetInlineStart: `${percent}%` }} />
      </div>
      <span className="seek__time num">{total}</span>
    </div>
  );
}
