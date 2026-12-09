import { act, renderHook } from "@testing-library/react";
import type { DragEvent, KeyboardEvent } from "react";
import { describe, expect, it, vi } from "vitest";

import { useRowReorder } from "../useRowReorder";

const setup = (count = 4) => {
  const onMove = vi.fn();
  const hook = renderHook(() =>
    useRowReorder({ count, onMove, describeMove: (from, to) => `${from}>${to}` }),
  );
  return { onMove, hook };
};
const key = (name: string, altKey = true) =>
  ({ key: name, altKey, preventDefault: vi.fn() }) as unknown as KeyboardEvent<HTMLElement>;
const drag = () =>
  ({ preventDefault: vi.fn(), dataTransfer: {} }) as unknown as DragEvent<HTMLElement>;

describe("useRowReorder", () => {
  it("maps Alt+ArrowUp on row 2 to move(2, 1) and announces it", () => {
    const { onMove, hook } = setup();
    act(() => hook.result.current.rowProps(2).onKeyDown(key("ArrowUp")));
    expect(onMove).toHaveBeenCalledWith(2, 1);
    expect(hook.result.current.announcement).toBe("2>1");
  });

  it("maps Alt+ArrowDown on row 1 to move(1, 2)", () => {
    const { onMove, hook } = setup();
    act(() => hook.result.current.rowProps(1).onKeyDown(key("ArrowDown")));
    expect(onMove).toHaveBeenCalledWith(1, 2);
  });

  it("ignores moves past either end and keys without Alt", () => {
    const { onMove, hook } = setup();
    act(() => hook.result.current.rowProps(0).onKeyDown(key("ArrowUp")));
    act(() => hook.result.current.rowProps(3).onKeyDown(key("ArrowDown")));
    act(() => hook.result.current.rowProps(2).onKeyDown(key("ArrowUp", false)));
    expect(onMove).not.toHaveBeenCalled();
  });

  it("maps a drop to move(from, to) and ignores a drop on the same row", () => {
    const { onMove, hook } = setup();
    act(() => hook.result.current.rowProps(3).onDragStart(drag()));
    act(() => hook.result.current.rowProps(0).onDragOver(drag()));
    act(() => hook.result.current.rowProps(0).onDrop(drag()));
    expect(onMove).toHaveBeenCalledWith(3, 0);

    act(() => hook.result.current.rowProps(1).onDragStart(drag()));
    act(() => hook.result.current.rowProps(1).onDrop(drag()));
    expect(onMove).toHaveBeenCalledTimes(1);
  });
});
