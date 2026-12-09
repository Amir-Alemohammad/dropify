import { DEFAULT_SORT, SORT_KEYS } from "../constants/sort";
import { SORT_LABELS, VIEW_HEADER_LABELS } from "../constants/labels";
import { useUiStore } from "../state/useUiStore";
import type { SortKey, ViewRoute } from "../types/view";

/** Picks how the open view is ordered; the choice is kept per view. */
export function SortSelect({ route }: { route: ViewRoute }) {
  const sort = useUiStore((state) => state.sorts[route] ?? DEFAULT_SORT);
  const setSort = useUiStore((state) => state.setSort);

  return (
    <select
      className="sort"
      aria-label={VIEW_HEADER_LABELS.sort}
      value={sort}
      onChange={(event) => setSort(route, event.target.value as SortKey)}
    >
      {SORT_KEYS.map((key) => (
        <option key={key} value={key}>
          {SORT_LABELS[key]}
        </option>
      ))}
    </select>
  );
}
