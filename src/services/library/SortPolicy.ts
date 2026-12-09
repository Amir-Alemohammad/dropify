import { COMMON_SORT_KEYS, DEFAULT_SORT, VIEW_SORTS } from "../../constants/sort";
import type { SortKey, ViewRoute } from "../../types/view";

/** Which sorts a view offers and which one it opens on. */
export class SortPolicy {
  static defaultFor(route: ViewRoute): SortKey {
    return VIEW_SORTS[route] ?? DEFAULT_SORT;
  }

  /** The common sorts, plus the view's own (Liked adds "Recently liked"). */
  static optionsFor(route: ViewRoute): readonly SortKey[] {
    const own = VIEW_SORTS[route];
    return own ? [own, ...COMMON_SORT_KEYS] : COMMON_SORT_KEYS;
  }
}
