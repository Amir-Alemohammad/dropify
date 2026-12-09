import { SORT_LABELS, VIEW_HEADER_LABELS } from "../constants/labels";
import { SortPolicy } from "../services/library/SortPolicy";
import { useViewSort } from "../hooks/useViewSort";
import type { SortSelectProps } from "../types/trackList";
import type { SortKey } from "../types/view";

/** Picks how the open view is ordered; the choice is kept per view. */
export function SortSelect({ route }: SortSelectProps) {
  const { sort, setSort } = useViewSort(route);

  return (
    <select
      className="sort"
      aria-label={VIEW_HEADER_LABELS.sort}
      value={sort}
      onChange={(event) => setSort(event.target.value as SortKey)}
    >
      {SortPolicy.optionsFor(route).map((key) => (
        <option key={key} value={key}>
          {SORT_LABELS[key]}
        </option>
      ))}
    </select>
  );
}
