import type { TrackId } from "../../types/generated/TrackId";
import type { ClickModifiers } from "../../types/selection";

/** The selected rows of a list (FR-006-7). Immutable: every change returns a new selection. */
export class Selection {
  private constructor(
    private readonly ids: ReadonlySet<TrackId>,
    private readonly anchor: TrackId | null,
  ) {}

  static empty(): Selection {
    return new Selection(new Set(), null);
  }

  get size(): number {
    return this.ids.size;
  }

  has(id: TrackId): boolean {
    return this.ids.has(id);
  }

  /** Applies a click on `id`; `order` is the visible order that ranges follow. */
  apply(order: readonly TrackId[], id: TrackId, modifiers: ClickModifiers): Selection {
    if (modifiers.range && this.anchor !== null) {
      return this.rangeTo(order, id);
    }
    if (modifiers.toggle) {
      return this.toggled(id);
    }
    return new Selection(new Set([id]), id);
  }

  /** The selected ids in visible order. */
  inOrder(order: readonly TrackId[]): TrackId[] {
    return order.filter((id) => this.ids.has(id));
  }

  /** Forgets rows that are no longer shown. */
  keepOnly(order: readonly TrackId[]): Selection {
    const kept = this.inOrder(order);
    if (kept.length === this.ids.size) {
      return this;
    }
    const anchor = this.anchor !== null && kept.includes(this.anchor) ? this.anchor : null;
    return new Selection(new Set(kept), anchor);
  }

  clear(): Selection {
    return this.size === 0 ? this : Selection.empty();
  }

  private rangeTo(order: readonly TrackId[], id: TrackId): Selection {
    const from = order.indexOf(this.anchor as TrackId);
    const to = order.indexOf(id);
    if (from < 0 || to < 0) {
      return new Selection(new Set([id]), id);
    }
    const [start, end] = from < to ? [from, to] : [to, from];
    return new Selection(new Set(order.slice(start, end + 1)), this.anchor);
  }

  private toggled(id: TrackId): Selection {
    const next = new Set(this.ids);
    if (!next.delete(id)) {
      next.add(id);
    }
    return new Selection(next, id);
  }
}
