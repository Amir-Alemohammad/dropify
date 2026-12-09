import type { PlayerEventKind } from "../types/player";

/**
 * Counts the core's events per kind, so a command's answer can tell whether a newer event overtook it.
 * Events are the source of truth: they come in order, while answers travel on their own path.
 */
export class EventSequence {
  private readonly counts: Record<PlayerEventKind, number> = { state: 0, queue: 0 };

  /** Records that an event of this kind arrived. */
  arrived(kind: PlayerEventKind): void {
    this.counts[kind] += 1;
  }

  /** The count now; take it when a command is sent. */
  mark(kind: PlayerEventKind): number {
    return this.counts[kind];
  }

  /** True when no event of this kind arrived since `mark` was taken. */
  isCurrent(kind: PlayerEventKind, mark: number): boolean {
    return this.counts[kind] === mark;
  }
}
