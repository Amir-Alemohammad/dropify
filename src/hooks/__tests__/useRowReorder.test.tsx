import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { type RefObject, createRef } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { useRowReorder } from "../useRowReorder";

const onMove = vi.fn();

function Rows({
  count = 4,
  busy = false,
  ownRef,
}: {
  count?: number;
  busy?: boolean;
  ownRef?: RefObject<HTMLElement | null>;
}) {
  const { listRef, rowProps, handleProps, announcement } = useRowReorder({
    listRef: ownRef,
    count,
    busy,
    onMove,
    describeMove: (from, to) => `${from}>${to}`,
  });
  return (
    <>
      <ul ref={listRef as RefObject<HTMLUListElement>}>
        {Array.from({ length: count }, (_, index) => (
          <li
            key={index}
            tabIndex={0}
            data-testid={`row-${index}`}
            ref={(row) => {
              if (row) {
                row.getBoundingClientRect = () =>
                  ({ top: index * 40, bottom: index * 40 + 40 }) as DOMRect;
              }
            }}
            {...rowProps(index)}
          >
            <span data-testid={`grip-${index}`} {...handleProps(index)} />
          </li>
        ))}
      </ul>
      <p role="status">{announcement}</p>
    </>
  );
}

const row = (index: number) => screen.getByTestId(`row-${index}`);
const grip = (index: number) => screen.getByTestId(`grip-${index}`);
const drag = (from: number, toY: number) => {
  fireEvent.pointerDown(grip(from), { button: 0, pointerId: 1, clientY: from * 40 + 20 });
  fireEvent.pointerMove(grip(from), { pointerId: 1, clientY: toY });
};

describe("useRowReorder", () => {
  afterEach(() => {
    cleanup();
    onMove.mockReset();
  });

  it("maps Alt+ArrowUp on row 2 to move(2, 1) and announces it", () => {
    render(<Rows />);
    fireEvent.keyDown(row(2), { key: "ArrowUp", altKey: true });
    expect(onMove).toHaveBeenCalledWith(2, 1);
    expect(screen.getByRole("status").textContent).toBe("2>1");
  });

  it("maps Alt+ArrowDown on row 1 to move(1, 2)", () => {
    render(<Rows />);
    fireEvent.keyDown(row(1), { key: "ArrowDown", altKey: true });
    expect(onMove).toHaveBeenCalledWith(1, 2);
  });

  it("ignores moves past either end and keys without Alt", () => {
    render(<Rows />);
    fireEvent.keyDown(row(0), { key: "ArrowUp", altKey: true });
    fireEvent.keyDown(row(3), { key: "ArrowDown", altKey: true });
    fireEvent.keyDown(row(2), { key: "ArrowUp" });
    expect(onMove).not.toHaveBeenCalled();
  });

  it("commits a pointer drag on release at the row under the pointer", () => {
    render(<Rows />);
    drag(3, 5);
    expect(row(3).getAttribute("data-dragging")).toBe("true");
    expect(row(0).getAttribute("data-drop-edge")).toBe("before");
    fireEvent.pointerUp(grip(3), { pointerId: 1 });
    expect(onMove).toHaveBeenCalledWith(3, 0);
    expect(row(0).getAttribute("data-drop-edge")).toBeNull();
  });

  it("drops below the last row as the last row, with an 'after' edge", () => {
    render(<Rows />);
    drag(0, 999);
    expect(row(3).getAttribute("data-drop-edge")).toBe("after");
    fireEvent.pointerUp(grip(0), { pointerId: 1 });
    expect(onMove).toHaveBeenCalledWith(0, 3);
  });

  it("does not move when released on the row it started from", () => {
    render(<Rows />);
    drag(2, 100);
    fireEvent.pointerUp(grip(2), { pointerId: 1 });
    expect(onMove).not.toHaveBeenCalled();
  });

  it("aborts on pointercancel, lost capture and Escape", () => {
    render(<Rows />);
    for (const abort of [
      () => fireEvent.pointerCancel(grip(3)),
      () => fireEvent.lostPointerCapture(grip(3)),
      () => fireEvent.keyDown(document, { key: "Escape" }),
    ]) {
      drag(3, 5);
      abort();
      fireEvent.pointerUp(grip(3), { pointerId: 1 });
    }
    expect(onMove).not.toHaveBeenCalled();
  });

  it("scrolls the surrounding list when the pointer nears its edge", () => {
    render(
      <div data-testid="scroller" style={{ overflowY: "auto" }}>
        <Rows />
      </div>,
    );
    const scroller = screen.getByTestId("scroller");
    scroller.getBoundingClientRect = () => ({ top: 0, bottom: 160 }) as DOMRect;
    drag(0, 150);
    expect(scroller.scrollTop).toBeGreaterThan(0);
  });

  it("commits the latest hover when the move and the release arrive before a re-render", () => {
    render(<Rows />);
    fireEvent.pointerDown(grip(3), { button: 0, pointerId: 1, clientY: 140 });
    act(() => {
      fireEvent.pointerMove(grip(3), { pointerId: 1, clientY: 5 });
      fireEvent.pointerUp(grip(3), { pointerId: 1 });
    });
    expect(onMove).toHaveBeenCalledWith(3, 0);
  });

  it("lets Escape abort a drag without reaching other Escape listeners", () => {
    const other = vi.fn();
    document.addEventListener("keydown", other);
    render(<Rows />);
    drag(3, 5);
    fireEvent.keyDown(document.body, { key: "Escape" });
    document.removeEventListener("keydown", other);
    expect(other).not.toHaveBeenCalled();
    expect(row(3).getAttribute("data-dragging")).toBe("false");
  });

  it("ignores gestures while busy", () => {
    render(<Rows busy />);
    fireEvent.keyDown(row(2), { key: "ArrowUp", altKey: true });
    drag(3, 5);
    fireEvent.pointerUp(grip(3), { pointerId: 1 });
    expect(onMove).not.toHaveBeenCalled();
  });

  it("uses the list element the caller gives, so the caller can share it with other hooks", () => {
    const shared = createRef<HTMLElement>();
    render(<Rows ownRef={shared} />);
    expect(shared.current?.tagName).toBe("UL");
    drag(3, 5);
    fireEvent.pointerUp(grip(3), { pointerId: 1 });
    expect(onMove).toHaveBeenCalledWith(3, 0);
  });

  it("moves the last row to the top and the first to the bottom", () => {
    render(<Rows />);
    fireEvent.keyDown(row(3), { key: "ArrowUp", altKey: true });
    fireEvent.keyDown(row(0), { key: "ArrowDown", altKey: true });
    drag(3, 5);
    fireEvent.pointerUp(grip(3), { pointerId: 1 });
    drag(0, 999);
    fireEvent.pointerUp(grip(0), { pointerId: 1 });
    expect(onMove.mock.calls).toEqual([
      [3, 2],
      [0, 1],
      [3, 0],
      [0, 3],
    ]);
  });
});
