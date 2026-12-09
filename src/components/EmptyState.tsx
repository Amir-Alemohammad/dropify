import { EMPTY_ICONS } from "../constants/trackList";
import type { EmptyStateProps } from "../types/trackList";
import { EmptyCopy } from "../utils/EmptyCopy";
import { Icon } from "./Icon";

/** What an empty view says will appear in it and how (FR-006-14). */
export function EmptyState({ route, query }: EmptyStateProps) {
  const { title, hint } = EmptyCopy.for(route, query);
  const icon = query.trim() === "" ? EMPTY_ICONS[route] : undefined;

  return (
    <div className="empty">
      {icon && <Icon name={icon} size={28} />}
      <strong>{title}</strong>
      {hint}
    </div>
  );
}
