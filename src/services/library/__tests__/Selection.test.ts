import { describe, expect, it } from "vitest";

import { Selection } from "../Selection";

const ORDER = [10, 20, 30, 40, 50];
const PLAIN = { toggle: false, range: false };
const TOGGLE = { toggle: true, range: false };
const RANGE = { toggle: false, range: true };

describe("Selection", () => {
  it("starts empty", () => {
    expect(Selection.empty().size).toBe(0);
  });

  it("a plain click selects only that row and anchors on it", () => {
    const selection = Selection.empty().apply(ORDER, 20, TOGGLE).apply(ORDER, 40, PLAIN);

    expect(selection.inOrder(ORDER)).toEqual([40]);
  });

  it("Ctrl+click adds and removes rows", () => {
    const added = Selection.empty().apply(ORDER, 20, PLAIN).apply(ORDER, 40, TOGGLE);
    expect(added.inOrder(ORDER)).toEqual([20, 40]);

    const removed = added.apply(ORDER, 20, TOGGLE);
    expect(removed.inOrder(ORDER)).toEqual([40]);
  });

  it("Shift+click selects the range from the anchor, in either direction", () => {
    const forward = Selection.empty().apply(ORDER, 20, PLAIN).apply(ORDER, 40, RANGE);
    expect(forward.inOrder(ORDER)).toEqual([20, 30, 40]);

    const backward = Selection.empty().apply(ORDER, 50, PLAIN).apply(ORDER, 30, RANGE);
    expect(backward.inOrder(ORDER)).toEqual([30, 40, 50]);
  });

  it("Shift+click keeps the anchor, so the range can shrink", () => {
    const selection = Selection.empty()
      .apply(ORDER, 20, PLAIN)
      .apply(ORDER, 50, RANGE)
      .apply(ORDER, 30, RANGE);

    expect(selection.inOrder(ORDER)).toEqual([20, 30]);
  });

  it("Shift+click without an anchor selects just that row", () => {
    expect(Selection.empty().apply(ORDER, 30, RANGE).inOrder(ORDER)).toEqual([30]);
  });

  it("ranges follow the visible order, not id order", () => {
    const shown = [50, 10, 40];
    const selection = Selection.empty().apply(shown, 50, PLAIN).apply(shown, 40, RANGE);

    expect(selection.inOrder(shown)).toEqual([50, 10, 40]);
  });

  it("lists selected rows in visible order whatever order they were picked in", () => {
    const selection = Selection.empty().apply(ORDER, 50, PLAIN).apply(ORDER, 10, TOGGLE);

    expect(selection.inOrder(ORDER)).toEqual([10, 50]);
  });

  it("drops rows that are no longer shown", () => {
    const selection = Selection.empty().apply(ORDER, 20, PLAIN).apply(ORDER, 40, TOGGLE);

    expect(selection.keepOnly([40, 50]).inOrder(ORDER)).toEqual([40]);
  });

  it("answers has() and clears", () => {
    const selection = Selection.empty().apply(ORDER, 20, PLAIN);

    expect(selection.has(20)).toBe(true);
    expect(selection.has(30)).toBe(false);
    expect(selection.clear().size).toBe(0);
  });
});
