import { AboutLine } from "../components/AboutLine";
import { Icon } from "../components/Icon";
import {
  BRAND_MARK,
  BRAND_NAME,
  NAV_ITEMS,
  NEEDS_TAGS_NAV_ID,
  PLAYLISTS_HEADING,
} from "../constants/layout";
import { LibrarySelectors } from "../state/librarySelectors";
import { useLibraryStore } from "../state/useLibraryStore";

import { FolderBox } from "./FolderBox";

export function Sidebar() {
  const needsTags = useLibraryStore(LibrarySelectors.needsTagsCount);

  return (
    <nav className="side" aria-label="Sidebar">
      <div className="brand">
        <span className="brand-mark" aria-hidden="true">
          {BRAND_MARK}
        </span>
        <span className="brand-name">{BRAND_NAME}</span>
      </div>
      <ul className="nav">
        {NAV_ITEMS.map((item, index) => (
          <li key={item.id}>
            <button type="button" aria-current={index === 0 ? "true" : undefined}>
              <Icon name={item.icon} />
              {item.label}
              {item.id === NEEDS_TAGS_NAV_ID && needsTags > 0 && (
                <span className="nav-count nav-count-warn">{needsTags}</span>
              )}
            </button>
          </li>
        ))}
      </ul>
      <p className="t-label pl-section">{PLAYLISTS_HEADING}</p>
      <FolderBox />
      <AboutLine />
    </nav>
  );
}
