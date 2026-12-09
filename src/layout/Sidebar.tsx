import { AboutLine } from "../components/AboutLine";
import { Icon } from "../components/Icon";
import {
  BRAND_MARK,
  BRAND_NAME,
  NAV_ID_OF_VIEW,
  NAV_ITEMS,
  NEEDS_TAGS_NAV_ID,
  PLAYLISTS_HEADING,
} from "../constants/layout";
import { useNavCounts } from "../hooks/useNavCounts";
import { useUiStore } from "../state/useUiStore";

import { FolderBox } from "./FolderBox";

export function Sidebar() {
  const counts = useNavCounts();
  const view = useUiStore((state) => state.view);
  const showView = useUiStore((state) => state.showView);
  const activeId = NAV_ID_OF_VIEW[view] ?? view;

  return (
    <nav className="side" aria-label="Sidebar">
      <div className="brand">
        <span className="brand-mark" aria-hidden="true">
          {BRAND_MARK}
        </span>
        <span className="brand-name">{BRAND_NAME}</span>
      </div>
      <ul className="nav">
        {NAV_ITEMS.map((item) => {
          const count = counts[item.id];
          const warn = item.id === NEEDS_TAGS_NAV_ID && count > 0;
          return (
            <li key={item.id}>
              <button
                type="button"
                aria-current={item.id === activeId ? "page" : undefined}
                onClick={() => showView(item.id)}
              >
                <Icon name={item.icon} />
                {item.label}
                <span className={warn ? "nav-count nav-count-warn" : "nav-count"}>{count}</span>
              </button>
            </li>
          );
        })}
      </ul>
      <p className="t-label pl-section">{PLAYLISTS_HEADING}</p>
      <FolderBox />
      <AboutLine />
    </nav>
  );
}
