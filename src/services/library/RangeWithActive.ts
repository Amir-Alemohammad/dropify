import { defaultRangeExtractor, type Range } from "@tanstack/react-virtual";

/** The virtual list's visible indexes, plus the active row wherever it is. */
export class RangeWithActive {
  static extract(range: Range, activeIndex: number): number[] {
    const indexes = defaultRangeExtractor(range);
    if (activeIndex < 0 || activeIndex >= range.count || indexes.includes(activeIndex)) {
      return indexes;
    }
    return [...indexes, activeIndex].sort((a, b) => a - b);
  }
}
