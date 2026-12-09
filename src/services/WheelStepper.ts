import { WHEEL_LINE_PX, WHEEL_NOTCH_PX, WHEEL_PAGE_PX } from "../constants/player";

/** Turns wheel movement into whole steps: a mouse notch is one step, a gentle touchpad swipe about one per notch's worth of travel. */
export class WheelStepper {
  private travel = 0;

  /** 1 for a step up, -1 for a step down, 0 while the travel has not reached a notch. */
  feed(deltaY: number, deltaMode: number): 1 | -1 | 0 {
    const pixels = deltaY * WheelStepper.pixelsPerUnit(deltaMode);
    if (pixels === 0) {
      return 0;
    }
    // Turning around starts the count again, so a reversal is never swallowed by leftover travel.
    this.travel = Math.sign(pixels) === Math.sign(this.travel) ? this.travel + pixels : pixels;
    if (Math.abs(this.travel) < WHEEL_NOTCH_PX) {
      return 0;
    }
    const direction = this.travel < 0 ? 1 : -1;
    this.travel = 0;
    return direction;
  }

  private static pixelsPerUnit(deltaMode: number): number {
    if (deltaMode === WheelEvent.DOM_DELTA_LINE) {
      return WHEEL_LINE_PX;
    }
    return deltaMode === WheelEvent.DOM_DELTA_PAGE ? WHEEL_PAGE_PX : 1;
  }
}
