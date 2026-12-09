/** Measures how far a list starts below the top of its scroll container (header, padding). */
export class ScrollMargin {
  /** Distance in px from the top of the scrolled content to the top of `list`. */
  static measure(scroller: HTMLElement, list: HTMLElement): number {
    const offset = list.getBoundingClientRect().top - scroller.getBoundingClientRect().top;
    return Math.max(0, Math.round(offset + scroller.scrollTop));
  }
}
