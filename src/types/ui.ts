import type { ButtonHTMLAttributes, ReactNode } from "react";

import type { ICON_NAMES } from "../constants/icons";

export type IconName = (typeof ICON_NAMES)[number];

export interface IconProps {
  name: IconName;
  /** Accessible name. Without it the icon is decorative (aria-hidden). */
  label?: string;
  /** Edge length in px. */
  size?: number;
}

export interface IconButtonProps extends Omit<
  ButtonHTMLAttributes<HTMLButtonElement>,
  "aria-label"
> {
  icon: IconName;
  /** Accessible name; required because the button shows only an icon. */
  label: string;
  /** Shows the button in the accent color, for a toggle that is on. */
  active?: boolean;
  /** Extra marks drawn over the icon, such as the repeat-one "1". */
  children?: ReactNode;
}

export type BidiTextTag = "span" | "div" | "p" | "h1" | "h2" | "h3" | "strong";

export interface BidiTextProps {
  text: string;
  as?: BidiTextTag;
  className?: string;
  /** Full text shown on hover when the visible text is truncated. */
  tooltip?: string;
}

/** sm = queue item (34 px), md = track row (40 px), lg = now playing (52 px), artist = fluid circle. */
export type CoverSize = "sm" | "md" | "lg" | "artist";

export interface CoverProps {
  /** Absolute path of a cached cover image; the generated gradient shows without it or if it fails to load. */
  coverPath?: string;
  /** Text the fallback gradient and initials come from (artist, or title when there is no artist). */
  label: string;
  size: CoverSize;
}

export interface CoverGradient {
  from: string;
  to: string;
}

export interface ModalDialogProps {
  /** Id of the heading that names the dialog. */
  labelledBy: string;
  onEscape: () => void;
  /** A wider box, for long read-only values such as a file path. */
  wide?: boolean;
  children: ReactNode;
}
