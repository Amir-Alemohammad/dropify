import type { Clock, PendingSeek } from "../types/player";
import { SEEK_HOLD_TIMEOUT_MS, SEEK_SETTLE_WINDOW_MS, SEEK_STEP_MS } from "../constants/player";

/**
 * Seek bar state without React: what the bar shows while dragging, what to seek to on release,
 * and how long to keep the target on screen so the bar does not jump back (FR-008-3).
 */
export class SeekController {
  private dragging = false;
  private dragTargetMs: number | null = null;
  private pending: PendingSeek | null = null;

  constructor(
    private readonly durationMs: number,
    private readonly now: Clock = Date.now,
  ) {}

  get isDragging(): boolean {
    return this.dragging;
  }

  /** Starts a drag; with a fraction it is also the click point. */
  beginDrag(fraction?: number): void {
    this.pending = null;
    this.dragging = true;
    this.dragTargetMs = null;
    if (fraction !== undefined) {
      this.dragTo(fraction);
    }
  }

  /** Ignored unless a drag is active, so a stray move can never start one. */
  dragTo(fraction: number): void {
    if (!this.dragging) {
      return;
    }
    this.dragTargetMs = this.fractionToMs(fraction);
  }

  /** The position to seek to, once; null when nothing was dragged. */
  release(): number | null {
    const target = this.dragTargetMs;
    this.cancelDrag();
    if (target !== null) {
      this.hold(target);
    }
    return target;
  }

  /** Aborts the drag without a seek and without holding a target (pointer cancel, lost capture). */
  cancelDrag(): void {
    this.dragging = false;
    this.dragTargetMs = null;
  }

  /** Arrow keys: the position to seek to, a step before or after what the bar shows. */
  step(positionMs: number, direction: 1 | -1): number {
    this.cancelDrag();
    const target = this.clamp(this.display(positionMs) + direction * SEEK_STEP_MS);
    this.hold(target);
    return target;
  }

  /** Home and End: the position to seek to for a fraction of the track. */
  jumpTo(fraction: number): number {
    this.cancelDrag();
    const target = this.fractionToMs(fraction);
    this.hold(target);
    return target;
  }

  /** What the bar shows for the latest position event. Pure; call `observe` for each event too. */
  display(positionMs: number): number {
    if (this.dragTargetMs !== null) {
      return this.dragTargetMs;
    }
    if (this.pending === null || this.hasSettled(this.pending, positionMs)) {
      return positionMs;
    }
    return this.pending.targetMs;
  }

  /** Takes in a position event: once it settled the seek, the held target is dropped for good. */
  observe(positionMs: number): void {
    if (this.pending !== null && this.hasSettled(this.pending, positionMs)) {
      this.pending = null;
    }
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
