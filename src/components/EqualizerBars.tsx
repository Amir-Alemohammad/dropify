import type { EqualizerBarsProps } from "../types/trackList";
/** Three animated bars for the playing row; they stand still while paused. */
export function EqualizerBars({ playing }: EqualizerBarsProps) {
  return (
    <span className={playing ? "eq" : "eq paused"} aria-hidden="true">
      <i />
      <i />
      <i />
    </span>
  );
}
