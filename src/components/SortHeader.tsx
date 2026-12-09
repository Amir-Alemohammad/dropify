import type { SortHeaderProps } from "../types/trackList";

/** A column header that sorts by its column; it reports the active sort through `aria-sort`. */
export function SortHeader({ column, active, onSort }: SortHeaderProps) {
  return (
    <span
      role="columnheader"
      className={column.className}
      aria-sort={active ? column.ariaSort : "none"}
    >
      <button
        type="button"
        className={active ? "th-sort is-active" : "th-sort"}
        onClick={() => onSort(column.sort)}
      >
        {column.label}
      </button>
    </span>
  );
}
