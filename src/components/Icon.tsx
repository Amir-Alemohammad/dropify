import { ICON_DEFAULT_SIZE, ICON_PATHS } from "../constants/icons";
import type { IconProps } from "../types/ui";

export function Icon({ name, label, size = ICON_DEFAULT_SIZE }: IconProps) {
  const a11y = label ? { role: "img", "aria-label": label } : { "aria-hidden": true };
  return (
    <svg
      className="icon"
      focusable="false"
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      {...a11y}
    >
      <path d={ICON_PATHS[name]} />
    </svg>
  );
}
