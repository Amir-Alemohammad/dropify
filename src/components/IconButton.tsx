import type { IconButtonProps } from "../types/ui";
import { Icon } from "./Icon";

/** Icon-only button; the label is required so it always has an accessible name. */
export function IconButton({ icon, label, className, ...rest }: IconButtonProps) {
  const classes = className ? `icon-btn ${className}` : "icon-btn";
  return (
    <button type="button" className={classes} aria-label={label} {...rest}>
      <Icon name={icon} />
    </button>
  );
}
