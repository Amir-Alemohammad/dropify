import { TRACK_LIST_LABELS } from "../constants/labels";
import { HEAD_COLUMNS } from "../constants/trackList";
import { SortPolicy } from "../services/library/SortPolicy";
import { useViewSort } from "../hooks/useViewSort";
import { useUiStore } from "../state/useUiStore";
import { SortHeader } from "./SortHeader";

/** Column titles above the rows; they stay in sight while the list scrolls. Title, artist, added and time sort the list, unless the view keeps its own order. */
export function TrackListHead() {
  const view = useUiStore((state) => state.view);
  const { sort, setSort } = useViewSort(view);
  const sortable = SortPolicy.isSortable(view);

  return (
    <div className="row th" role="row">
      <span className="idx" aria-hidden="true">
        {TRACK_LIST_LABELS.number}
      </span>
      <span aria-hidden="true" />
      {HEAD_COLUMNS.map((column) =>
        sortable ? (
          <SortHeader
            key={column.sort}
            column={column}
            active={sort === column.sort}
            onSort={setSort}
          />
        ) : (
          <span key={column.sort} role="columnheader" className={column.className}>
            {column.label}
          </span>
        ),
      )}
      <span aria-hidden="true" />
    </div>
  );
}
