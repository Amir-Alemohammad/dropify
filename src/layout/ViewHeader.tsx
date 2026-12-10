import { BidiText } from "../components/BidiText";
import { Icon } from "../components/Icon";
import { SortSelect } from "../components/SortSelect";
import { VIEW_HEADER_LABELS, VIEW_LABELS } from "../constants/labels";
import { useUiStore } from "../state/useUiStore";
import type { ViewHeaderProps } from "../types/trackList";
import { NarrowRescanButton } from "./NarrowRescanButton";

/** The top of a view: label, title, summary line, actions, search and sort (FR-006-2). */
export function ViewHeader({ route, title, subtitle, actions, sortable }: ViewHeaderProps) {
  const query = useUiStore((state) => state.query);
  const setQuery = useUiStore((state) => state.setQuery);
  const heading = VIEW_LABELS[route];

  return (
    <header className="head">
      <div className="head-top">
        <div className="head-title">
          <span className="t-label">{heading.eyebrow}</span>
          <h1 className="t-view-title">
            <BidiText text={title ?? heading.title} />
          </h1>
          <p className="t-secondary head-sub">{subtitle}</p>
        </div>
        {actions && <div className="head-actions">{actions}</div>}
      </div>
      <div className="toolbar">
        <label className="search">
          <Icon name="search" />
          <input
            type="search"
            dir="auto"
            aria-label={VIEW_HEADER_LABELS.search}
            placeholder={VIEW_HEADER_LABELS.searchPlaceholder}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </label>
        {sortable && <SortSelect route={route} />}
        <NarrowRescanButton />
      </div>
    </header>
  );
}
