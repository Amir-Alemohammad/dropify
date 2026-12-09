import { COMMON_SORT_KEYS, DEFAULT_SORT, VIEW_SORTS } from "../../constants/sort";
import { OWN_ORDER_VIEWS } from "../../constants/views";
import type { SortKey, ViewRoute } from "../../types/view";

/** Which sorts a view offers and which one it opens on. */
export class SortPolicy {
  static defaultFor(route: ViewRoute): SortKey {
    return VIEW_SORTS[route] ?? DEFAULT_SORT;
  }

  /** A playlist keeps its own order, so it has nothing to sort. */
  static isSortable(route: ViewRoute): boolean {
    return !OWN_ORDER_VIEWS.includes(route);
  }

  /** The sort in force: the stored choice, except in a view that keeps its own order. */
  static effectiveFor(route: ViewRoute, stored: SortKey | undefined): SortKey {
    return SortPolicy.isSortable(route)
      ? (stored ?? SortPolicy.defaultFor(route))
      : SortPolicy.defaultFor(route);
  }

  /** The common sorts, plus the view's own (Liked adds "Recently liked"). */
  static optionsFor(route: ViewRoute): readonly SortKey[] {
    const own = VIEW_SORTS[route];
    return own ? [own, ...COMMON_SORT_KEYS] : COMMON_SORT_KEYS;
  }
}
