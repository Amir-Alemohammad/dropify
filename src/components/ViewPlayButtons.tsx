import { VIEW_HEADER_LABELS } from "../constants/labels";
import { ViewPlayback } from "../services/ViewPlayback";
import type { PlayContext } from "../types/generated/PlayContext";
import { Icon } from "./Icon";

/** Play and Shuffle for the view's current list; disabled when the list is empty. */
export function ViewPlayButtons({ context }: { context: PlayContext }) {
  const empty = context.track_ids.length === 0;
  return (
    <>
      <button
        type="button"
        className="btn primary"
        disabled={empty}
        onClick={() => void ViewPlayback.playFromFirst(context)}
      >
        <Icon name="play" size={16} />
        {VIEW_HEADER_LABELS.play}
      </button>
      <button
        type="button"
        className="btn ghost"
        disabled={empty}
        onClick={() => void ViewPlayback.shuffle(context)}
      >
        <Icon name="shuffle" size={16} />
        {VIEW_HEADER_LABELS.shuffle}
      </button>
    </>
  );
}
