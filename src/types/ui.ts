export const ICON_NAMES = [
  "library",
  "clock",
  "users",
  "tag",
  "heart",
  "list",
  "plus",
  "search",
  "play",
  "pause",
  "next",
  "previous",
  "shuffle",
  "repeat",
  "repeat-one",
  "queue",
  "volume",
  "more",
  "edit",
  "play-next",
  "close",
  "folder",
] as const;

export type IconName = (typeof ICON_NAMES)[number];

export interface IconProps {
  name: IconName;
  /** Accessible name. Without it the icon is decorative (aria-hidden). */
  label?: string;
  /** Edge length in px. */
  size?: number;
}

export type BidiTextTag = "span" | "div" | "p" | "h1" | "h2" | "h3" | "strong";

export interface BidiTextProps {
  text: string;
  as?: BidiTextTag;
  className?: string;
}
