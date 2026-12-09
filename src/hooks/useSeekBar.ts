import { useEffect, useMemo, useReducer, useRef } from "react";

import { SeekController } from "../services/SeekController";
import { SEEK_HOLD_REDRAW_MARGIN_MS, SEEK_HOLD_TIMEOUT_MS } from "../constants/player";
import { usePlayerStore } from "../state/usePlayerStore";
import type { SeekBarBinding } from "../types/player";

/**
 * Connects a SeekController to the player: drag and keys seek once, and the bar redraws
 * while dragging and when a held target times out. A new track or duration starts afresh.
 */
export function useSeekBar(
  trackId: number | null,
  durationMs: number,
  positionMs: number,
): SeekBarBinding {
  const seek = usePlayerStore((state) => state.seek);
  const [, redraw] = useReducer((tick: number) => tick + 1, 0);
  const holdTimer = useRef<ReturnType<typeof setTimeout>>(undefined);

  // eslint-disable-next-line react-hooks/exhaustive-deps -- a new track restarts the controller
  const controller = useMemo(() => new SeekController(durationMs), [trackId, durationMs]);

  const shownMs = controller.display(positionMs);
  useEffect(() => {
    controller.observe(positionMs);
  }, [controller, positionMs]);

  useEffect(() => () => clearTimeout(holdTimer.current), []);

  const sendSeek = (targetMs: number) => {
    void seek(targetMs);
    clearTimeout(holdTimer.current);
    holdTimer.current = setTimeout(redraw, SEEK_HOLD_TIMEOUT_MS + SEEK_HOLD_REDRAW_MARGIN_MS);
    redraw();
  };

  return {
    shownMs,
    beginDrag: (fraction) => {
      controller.beginDrag(fraction);
      redraw();
    },
    dragTo: (fraction) => {
      controller.dragTo(fraction);
      redraw();
    },
    cancelDrag: () => {
      controller.cancelDrag();
      redraw();
    },
    release: () => {
      const target = controller.release();
      if (target !== null) {
        sendSeek(target);
      }
    },
    jumpTo: (fraction) => sendSeek(controller.jumpTo(fraction)),
    step: (direction) => sendSeek(controller.step(positionMs, direction)),
  };
}
