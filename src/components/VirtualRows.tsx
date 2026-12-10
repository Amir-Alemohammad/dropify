import { useEffect, useRef } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";

import { useScrollMargin } from "../hooks/useScrollMargin";
import { RangeWithActive } from "../services/library/RangeWithActive";
import { TRACK_ROW_HEIGHT, VIRTUAL_INITIAL_RECT, VIRTUAL_OVERSCAN } from "../constants/trackList";
import type { VirtualRowsProps } from "../types/trackList";

/** Draws only the rows in view (and a few around them) of a very long list (FR-006-16, ADR-0003). */
export function VirtualRows({
  tracks,
  rowKeys,
  activeIndex,
  scrollTarget,
  revealIndex,
  scrollRef,
  renderRow,
}: VirtualRowsProps) {
  const listRef = useRef<HTMLDivElement>(null);
  // The sticky header sits above the rows in the same scroll element; the window must skip it.
  const scrollMargin = useScrollMargin(scrollRef, listRef);
  // The virtualizer returns functions React Compiler cannot memoize; the rule only skips this component.
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: tracks.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => TRACK_ROW_HEIGHT,
    overscan: VIRTUAL_OVERSCAN,
    initialRect: VIRTUAL_INITIAL_RECT,
    scrollMargin,
    // The row that holds the tab stop and focus stays drawn, so scrolling away does not drop focus.
    rangeExtractor: (range) => RangeWithActive.extract(range, activeIndex),
  });

  // Only a keyboard move scrolls; mounting, sorting and searching leave the scroll position alone.
  useEffect(() => {
    if (scrollTarget !== null) {
      virtualizer.scrollToIndex(scrollTarget);
    }
  }, [virtualizer, scrollTarget]);

  const frame = useRef(0);
  useEffect(() => () => cancelAnimationFrame(frame.current), []);

  // On first mount the virtualizer attaches to the scroll element after this effect; waiting a
  // frame keeps its first (top) position from overwriting the reveal. The request is already
  // cleared by then, so the frame is cancelled only when the component unmounts.
  useEffect(() => {
    if (revealIndex !== null) {
      frame.current = requestAnimationFrame(() =>
        virtualizer.scrollToIndex(revealIndex, { align: "center" }),
      );
    }
  }, [virtualizer, revealIndex]);

  return (
    <div ref={listRef} className="virtual-rows" style={{ height: virtualizer.getTotalSize() }}>
      {virtualizer.getVirtualItems().map((item) => (
        <div
          key={rowKeys[item.index]}
          className="virtual-row"
          style={{ height: item.size, transform: `translateY(${item.start - scrollMargin}px)` }}
        >
          {renderRow(tracks[item.index], item.index)}
        </div>
      ))}
    </div>
  );
}
