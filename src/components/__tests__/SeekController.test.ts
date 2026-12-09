import { describe, expect, it } from "vitest";

import { SEEK_HOLD_TIMEOUT_MS, SEEK_STEP_MS } from "../../constants/player";
import { SeekController } from "../SeekController";

const DURATION = 200_000;

/** What the hook does for a position event: render with it, then take it in. */
const show = (controller: SeekController, positionMs: number): number => {
  const shown = controller.display(positionMs);
  controller.observe(positionMs);
  return shown;
};

describe("SeekController", () => {
  const make = (now = { value: 0 }) => ({
    now,
    controller: new SeekController(DURATION, () => now.value),
  });

  it("shows the incoming position when idle", () => {
    expect(make().controller.display(12_000)).toBe(12_000);
  });

  it("shows the drag target, not incoming positions, while dragging", () => {
    const { controller } = make();
    controller.beginDrag();
    controller.dragTo(0.5);

    expect(controller.display(1_000)).toBe(100_000);
    expect(controller.display(2_000)).toBe(100_000);
    expect(controller.isDragging).toBe(true);
  });

  it("clamps the drag fraction to the bar", () => {
    const { controller } = make();
    controller.beginDrag();
    controller.dragTo(1.4);
    expect(controller.display(0)).toBe(DURATION);
    controller.dragTo(-2);
    expect(controller.display(0)).toBe(0);
  });

  it("releases the target once, then null", () => {
    const { controller } = make();
    controller.beginDrag();
    controller.dragTo(0.25);

    expect(controller.release()).toBe(50_000);
    expect(controller.release()).toBeNull();
    expect(controller.isDragging).toBe(false);
  });

  it("seeks to the click point on begin plus release without a move", () => {
    const { controller } = make();
    controller.beginDrag(0.75);
    expect(controller.release()).toBe(150_000);
  });

  it("releases null when no drag began", () => {
    expect(make().controller.release()).toBeNull();
  });

  it("keeps showing the target after release until a position at or after it arrives", () => {
    const { controller } = make();
    controller.beginDrag(0.5);
    controller.release();

    expect(show(controller, 30_000)).toBe(100_000);
    expect(show(controller, 99_750)).toBe(100_000);
    expect(show(controller, 100_250)).toBe(100_250);
    expect(show(controller, 102_000)).toBe(102_000);
  });

  it("keeps the target after a backward seek while stale later positions arrive", () => {
    const { controller } = make();
    controller.beginDrag(0.1);
    controller.release();

    expect(show(controller, 150_000)).toBe(20_000);
    expect(show(controller, 20_250)).toBe(20_250);
  });

  it("stops holding the target after the timeout", () => {
    const { controller, now } = make();
    controller.beginDrag(0.5);
    controller.release();

    now.value = SEEK_HOLD_TIMEOUT_MS - 1;
    expect(controller.display(1_000)).toBe(100_000);
    now.value = SEEK_HOLD_TIMEOUT_MS;
    expect(controller.display(1_000)).toBe(1_000);
  });

  it("steps forward by 5 seconds and holds the new target", () => {
    const { controller } = make();
    expect(controller.step(10_000, 1)).toBe(10_000 + SEEK_STEP_MS);
    expect(controller.display(10_250)).toBe(15_000);
  });

  it("accumulates repeated steps from the held target", () => {
    const { controller } = make();
    controller.step(10_000, 1);
    expect(controller.step(10_250, 1)).toBe(20_000);
  });

  it("clamps steps to the duration and to zero", () => {
    const { controller } = make();
    expect(controller.step(DURATION - 1_000, 1)).toBe(DURATION);
    expect(make().controller.step(2_000, -1)).toBe(0);
  });

  it("display has no side effects", () => {
    const { controller } = make();
    controller.beginDrag(0.5);
    controller.release();

    expect(controller.display(100_250)).toBe(100_250);
    expect(controller.display(102_000)).toBe(100_000);
  });

  it("cancels a drag without a seek or a hold", () => {
    const { controller } = make();
    controller.beginDrag(0.5);
    controller.cancelDrag();

    expect(controller.isDragging).toBe(false);
    expect(controller.release()).toBeNull();
    expect(controller.display(7_000)).toBe(7_000);
  });

  it("ignores a move when no drag is active", () => {
    const { controller } = make();
    controller.dragTo(0.5);
    expect(controller.isDragging).toBe(false);
    expect(controller.display(7_000)).toBe(7_000);
  });

  it("a step during a drag ends the drag, so release does not seek the old target", () => {
    const { controller } = make();
    controller.beginDrag(0.5);
    controller.step(10_000, 1);
    expect(controller.release()).toBeNull();
  });

  it("seeks to the very end", () => {
    const { controller } = make();
    controller.beginDrag(1);
    expect(controller.release()).toBe(DURATION);
    expect(show(controller, DURATION - 3_000)).toBe(DURATION);
  });
});
