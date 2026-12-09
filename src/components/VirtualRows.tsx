import { useEffect } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";

import { RangeWithActive } from "../services/library/RangeWithActive";
import { TRACK_ROW_HEIGHT, VIRTUAL_INITIAL_RECT, VIRTUAL_OVERSCAN } from "../constants/trackList";
import type { VirtualRowsProps } from "../types/trackList";

/** Draws only the rows in view (and a few around them) of a very long list (FR-006-16, ADR-0003). */
export function VirtualRows({
  tracks,
  activeIndex,
  scrollTarget,
  scrollRef,
  renderRow,
}: VirtualRowsProps) {
  // The virtualizer returns functions React Compiler cannot memoize; the rule only skips this component.
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: tracks.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => TRACK_ROW_HEIGHT,
    overscan: VIRTUAL_OVERSCAN,
    initialRect: VIRTUAL_INITIAL_RECT,
    // The row that holds the tab stop and focus stays drawn, so scrolling away does not drop focus.
    rangeExtractor: (range) => RangeWithActive.extract(range, activeIndex),
  });

  // Only a keyboard move scrolls; mounting, sorting and searching leave the scroll position alone.
  useEffect(() => {
    if (scrollTarget !== null) {
      virtualizer.scrollToIndex(scrollTarget);
    }
  }, [virtualizer, scrollTarget]);

  return (
    <div className="virtual-rows" style={{ height: virtualizer.getTotalSize() }}>
      {virtualizer.getVirtualItems().map((item) => (
        <div
          key={tracks[item.index].id}
          className="virtual-row"
          style={{ height: item.size, transform: `translateY(${item.start}px)` }}
        >
          {renderRow(tracks[item.index], item.index)}
        </div>
      ))}
    </div>
  );
}
