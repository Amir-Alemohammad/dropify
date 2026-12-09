/** Where a pointer is along a bar, as a fraction of its width (not clamped); 0 for a bar with no width. */
export function pointerFraction(bar: { left: number; width: number }, clientX: number): number {
  return bar.width > 0 ? (clientX - bar.left) / bar.width : 0;
}
