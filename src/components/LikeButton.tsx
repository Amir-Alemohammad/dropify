import { LikeAction } from "../services/library/LikeAction";
import type { LikeButtonProps } from "../types/trackList";
import { IconButton } from "./IconButton";

/** The like heart of a track; its state is the track's, which `library:changed` keeps current. */
export function LikeButton({ track, label, className, tabIndex }: LikeButtonProps) {
  return (
    <IconButton
      icon="heart"
      label={label}
      className={className}
      tabIndex={tabIndex}
      active={track.liked}
      aria-pressed={track.liked}
      onClick={() => void LikeAction.toggle(track.id)}
    />
  );
}
