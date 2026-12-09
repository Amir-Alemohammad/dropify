import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { TRACK_ROW_HEIGHT } from "../../constants/trackList";
import { EntryKeys } from "../../utils/EntryKeys";
import { VirtualRows } from "../VirtualRows";

const HEADER_HEIGHT = 520;
const ROWS = 3000;
const tracks = Array.from({ length: ROWS }, (_, index) => makeTrack(index + 1));
const rowKeys = EntryKeys.forIds(tracks.map((track) => track.id));

function stubLayout() {
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, value: 800 });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, value: 600 });
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
    this: HTMLElement,
  ) {
    const top = this.classList.contains("virtual-rows") ? HEADER_HEIGHT : 0;
    return { top, bottom: top, left: 0, right: 0, width: 0, height: 0, x: 0, y: top } as DOMRect;
  });
}

describe("VirtualRows", () => {
  beforeEach(stubLayout);
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    Reflect.deleteProperty(HTMLElement.prototype, "clientWidth");
    Reflect.deleteProperty(HTMLElement.prototype, "clientHeight");
  });

  it("skips the header above the rows when it picks the window", () => {
    const scroller = document.createElement("div");
    document.body.append(scroller);
    const { container } = render(
      <VirtualRows
        tracks={tracks}
        rowKeys={rowKeys}
        activeIndex={0}
        scrollTarget={null}
        revealIndex={null}
        scrollRef={{ current: scroller }}
        renderRow={(track) => <span data-id={track.id} />}
      />,
      { container: scroller },
    );
    scroller.scrollTop = HEADER_HEIGHT + 500 * TRACK_ROW_HEIGHT;
    fireEvent.scroll(scroller);

    const ids = Array.from(container.querySelectorAll("[data-id]")).map((node) =>
      Number(node.getAttribute("data-id")),
    );
    expect(ids).toContain(501);
  });

  it("places rows from the top of their own list, not of the scroll area", () => {
    const scroller = document.createElement("div");
    document.body.append(scroller);
    const { container } = render(
      <VirtualRows
        tracks={tracks}
        rowKeys={rowKeys}
        activeIndex={0}
        scrollTarget={null}
        revealIndex={null}
        scrollRef={{ current: scroller }}
        renderRow={(track) => <span data-id={track.id} />}
      />,
      { container: scroller },
    );

    const firstRow = container.querySelector<HTMLElement>(".virtual-row");
    expect(firstRow?.style.transform).toBe("translateY(0px)");
  });
});
