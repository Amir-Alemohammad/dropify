import { SEEK_HOLD_TIMEOUT_MS, SEEK_SETTLE_WINDOW_MS, SEEK_STEP_MS } from "../constants/player";

type Clock = () => number;

/** A seek that was sent but not yet confirmed by a position event. */
interface PendingSeek {
  targetMs: number;
  sentAt: number;
}

/**
 * Seek bar state without React: what the bar shows while dragging, what to seek to on release,
 * and how long to keep the target on screen so the bar does not jump back (FR-008-3).
 */
export class SeekController {
  private dragTargetMs: number | null = null;
  private pending: PendingSeek | null = null;

  constructor(
    private readonly durationMs: number,
    private readonly now: Clock = Date.now,
  ) {}

  get isDragging(): boolean {
    return this.dragTargetMs !== null;
  }

  /** Starts a drag; with a fraction it is also the click point. */
  beginDrag(fraction?: number): void {
    this.pending = null;
    this.dragTargetMs = null;
    if (fraction !== undefined) {
      this.dragTo(fraction);
    }
  }

  dragTo(fraction: number): void {
    this.dragTargetMs = this.fractionToMs(fraction);
  }

  /** The position to seek to, once; null when nothing was dragged. */
  release(): number | null {
    const target = this.dragTargetMs;
    this.dragTargetMs = null;
    if (target !== null) {
      this.hold(target);
    }
    return target;
  }

  /** Arrow keys: the position to seek to, a step before or after what the bar shows. */
  step(positionMs: number, direction: 1 | -1): number {
    const target = this.clamp(this.display(positionMs) + direction * SEEK_STEP_MS);
    this.hold(target);
    return target;
  }

  /** What the bar shows for the latest position event. */
  display(positionMs: number): number {
    if (this.dragTargetMs !== null) {
      return this.dragTargetMs;
    }
    if (this.pending === null) {
      return positionMs;
    }
    if (this.hasSettled(this.pending, positionMs)) {
      this.pending = null;
      return positionMs;
    }
    return this.pending.targetMs;
  }

  private hold(targetMs: number): void {
    this.pending = { targetMs, sentAt: this.now() };
  }

  /** Settled on the first position at or just after the target, or when the hold timed out. */
  private hasSettled(pending: PendingSeek, positionMs: number): boolean {
    const timedOut = this.now() - pending.sentAt >= SEEK_HOLD_TIMEOUT_MS;
    const offset = positionMs - pending.targetMs;
    return timedOut || (offset >= 0 && offset <= SEEK_SETTLE_WINDOW_MS);
  }

  private fractionToMs(fraction: number): number {
    return this.clamp(Math.round(fraction * this.durationMs));
  }

  private clamp(ms: number): number {
    return Math.min(this.durationMs, Math.max(0, ms));
  }
}
