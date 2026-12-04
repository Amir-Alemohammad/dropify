import { TAG_EDITOR_LABELS } from "../constants/labels";
import type { GuessedHintProps } from "../types/tags";

/** Small note beside a field whose value was guessed from the file name. */
export function GuessedHint({ visible }: GuessedHintProps) {
  return visible ? <span className="guessed-hint">{TAG_EDITOR_LABELS.guessed}</span> : null;
}
