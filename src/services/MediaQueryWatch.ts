/** Reads one CSS media query and reports when it starts or stops matching. */
export class MediaQueryWatch {
  constructor(private readonly query: string) {}

  matches = (): boolean =>
    typeof window.matchMedia === "function" && window.matchMedia(this.query).matches;

  /** Calls `onChange` when the window crosses the breakpoint; returns the unsubscribe function. */
  subscribe = (onChange: () => void): (() => void) => {
    if (typeof window.matchMedia !== "function") {
      return () => {};
    }
    const list = window.matchMedia(this.query);
    list.addEventListener("change", onChange);
    return () => list.removeEventListener("change", onChange);
  };
}
