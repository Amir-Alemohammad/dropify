import {
  FROM_LIGHTNESS,
  FROM_SATURATION,
  HUE_COUNT,
  HUE_OFFSET,
  TO_LIGHTNESS,
  TO_SATURATION,
} from "../constants/cover";
import type { CoverGradient } from "../types/ui";
import { hashHue } from "./hashHue";

/** Two hsl colors derived from the label, so a label always gets the same cover. */
export function coverGradient(label: string): CoverGradient {
  const hue = hashHue(label);
  const toHue = (hue + HUE_OFFSET) % HUE_COUNT;
  return {
    from: `hsl(${hue} ${FROM_SATURATION}% ${FROM_LIGHTNESS}%)`,
    to: `hsl(${toHue} ${TO_SATURATION}% ${TO_LIGHTNESS}%)`,
  };
}
