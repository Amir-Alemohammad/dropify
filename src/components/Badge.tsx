import type { BadgeProps } from "../types/trackList";

/** A small status mark in a track's title cell: New, Needs tags, or a playback error. */
export function Badge({ kind, label, tooltip }: BadgeProps) {
  return (
    <span className={`badge badge--${kind}`} title={tooltip}>
      {label}
    </span>
  );
}
