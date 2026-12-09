import { type RefObject, useLayoutEffect, useState } from "react";

import { ScrollMargin } from "../services/library/ScrollMargin";

/** The space above a list inside its scroll container; kept current when the window resizes. */
export function useScrollMargin(
  scrollRef: RefObject<HTMLElement | null>,
  listRef: RefObject<HTMLElement | null>,
): number {
  const [margin, setMargin] = useState(0);

  useLayoutEffect(() => {
    const measure = () => {
      if (scrollRef.current && listRef.current) {
        setMargin(ScrollMargin.measure(scrollRef.current, listRef.current));
      }
    };
    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, [scrollRef, listRef]);

  return margin;
}
