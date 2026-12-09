import { MENU_VIEWPORT_MARGIN } from "../../constants/layout";
import type { BoxSize, MenuPosition } from "../../types/menu";

/** Keeps a popup menu inside the window. */
export class MenuPlacement {
  static clamp(x: number, y: number, menu: BoxSize, viewport: BoxSize): MenuPosition {
    return {
      left: MenuPlacement.axis(x, menu.width, viewport.width),
      top: MenuPlacement.axis(y, menu.height, viewport.height),
    };
  }

  private static axis(start: number, size: number, available: number): number {
    const farthest = available - size - MENU_VIEWPORT_MARGIN;
    return Math.max(MENU_VIEWPORT_MARGIN, Math.min(start, farthest));
  }
}
