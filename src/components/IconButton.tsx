import type { IconButtonProps } from "../types/ui";
import { Icon } from "./Icon";

/** Icon-only button; the label is required so it always has an accessible name. `active` turns it accent-colored. */
export function IconButton({ icon, label, className, active, children, ...rest }: IconButtonProps) {
  const classes = ["icon-btn", active ? "is-on" : "", className ?? ""].filter(Boolean).join(" ");
  return (
    <button type="button" className={classes} aria-label={label} {...rest}>
      <Icon name={icon} />
      {children}
    </button>
  );
}
