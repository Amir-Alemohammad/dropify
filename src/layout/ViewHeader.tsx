import { Icon } from "../components/Icon";
import { DEFAULT_VIEW_TITLE } from "../constants/layout";

export function ViewHeader() {
  return (
    <header className="head">
      <h1 className="t-view-title">{DEFAULT_VIEW_TITLE}</h1>
      <label className="search">
        <Icon name="search" />
        <input type="search" aria-label="Search" placeholder="Search tracks" />
      </label>
    </header>
  );
}
