import type { KeyboardEvent, PointerEvent } from "react";

import { PLAYER_LABELS } from "../constants/labels";
import { useSeekBar } from "../hooks/useSeekBar";
import { useLibraryStore } from "../state/useLibraryStore";
import { usePlayerStore } from "../state/usePlayerStore";
import { formatClock } from "../utils/formatClock";

const KEY_DIRECTION = { ArrowRight: 1, ArrowLeft: -1 } as const;

/** Seek slider with elapsed and total time; drag shows the target and seeks once on release (FR-008-3). */
export function SeekBar() {
  const current = usePlayerStore((state) => state.player.current);
  const positionMs = usePlayerStore((state) => state.player.position_ms);
  const durationMs = useLibraryStore((state) =>
    current === null ? 0 : (state.tracksById[current]?.duration_ms ?? 0),
  );
  const seek = useSeekBar(current, durationMs, positionMs);
  const disabled = durationMs <= 0;

  const fractionOf = (event: PointerEvent<HTMLDivElement>): number => {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    return width > 0 ? (event.clientX - left) / width : 0;
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    event.currentTarget.setPointerCapture(event.pointerId);
    seek.beginDrag(fractionOf(event));
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (seek.isDragging) {
      seek.dragTo(fractionOf(event));
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const direction = KEY_DIRECTION[event.key as keyof typeof KEY_DIRECTION];
    if (direction !== undefined) {
      event.preventDefault();
      seek.step(direction);
    }
  };

  const elapsed = formatClock(seek.shownMs);
  const total = formatClock(durationMs);
  const percent = disabled ? 0 : (seek.shownMs / durationMs) * 100;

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
        aria-valuenow={Math.floor(seek.shownMs / 1000)}
        aria-valuetext={`${elapsed} ${PLAYER_LABELS.seekOf} ${total}`}
        aria-disabled={disabled}
        tabIndex={disabled ? -1 : 0}
        onPointerDown={disabled ? undefined : onPointerDown}
        onPointerMove={disabled ? undefined : onPointerMove}
        onPointerUp={disabled ? undefined : seek.release}
        onPointerCancel={disabled ? undefined : seek.release}
        onKeyDown={disabled ? undefined : onKeyDown}
      >
        <div className="seek__fill" style={{ width: `${percent}%` }} />
        <div className="seek__thumb" style={{ insetInlineStart: `${percent}%` }} />
      </div>
      <span className="seek__time num">{total}</span>
    </div>
  );
}
