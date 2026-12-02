import { ICON_PATHS } from "../constants/icons";
import type { IconProps } from "../types/ui";

const DEFAULT_SIZE = 18;

export function Icon({ name, label, size = DEFAULT_SIZE }: IconProps) {
  const a11y = label ? { role: "img", "aria-label": label } : { "aria-hidden": true };
  return (
    <svg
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
