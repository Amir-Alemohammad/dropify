import { useState } from "react";

import { GRADIENT_ANGLE_DEG } from "../constants/cover";
import { TauriBridge } from "../services/TauriBridge";
import type { CoverProps } from "../types/ui";
import { coverGradient } from "../utils/coverGradient";
import { initials } from "../utils/initials";

/** Cover art from the cover cache, or a generated gradient with initials (FR-001-9). */
export function Cover({ coverPath, label, size }: CoverProps) {
  const [failedPath, setFailedPath] = useState<string | undefined>();

  const showImage = coverPath !== undefined && coverPath !== failedPath;
  const { from, to } = coverGradient(label);
  const style = showImage
    ? undefined
    : { background: `linear-gradient(${GRADIENT_ANGLE_DEG}deg, ${from}, ${to})` };

  return (
    <div className={`cover cover--${size}`} aria-hidden="true" style={style}>
      {showImage ? (
        <img
          className="cover__image"
          src={TauriBridge.assetUrl(coverPath)}
          alt=""
          onError={() => setFailedPath(coverPath)}
        />
      ) : (
        <span dir="auto">{initials(label)}</span>
      )}
    </div>
  );
}
