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
