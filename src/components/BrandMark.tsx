import {
  BRAND_MARK_DROP_PATH,
  BRAND_MARK_FLAG_PATH,
  BRAND_MARK_STEM,
  BRAND_MARK_VIEW_BOX,
} from "../constants/brandMark";

/** The logo tile: the accent square with the Drop Note glyph, decorative next to the app name. */
export function BrandMark() {
  return (
    <span className="brand-mark" data-testid="brand-mark" aria-hidden="true">
      <svg viewBox={BRAND_MARK_VIEW_BOX} fill="currentColor" focusable="false">
        <path d={BRAND_MARK_DROP_PATH} />
        <rect {...BRAND_MARK_STEM} />
        <path d={BRAND_MARK_FLAG_PATH} />
      </svg>
    </span>
  );
}
