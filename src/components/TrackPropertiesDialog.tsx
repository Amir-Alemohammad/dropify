import { useEffect, useRef, useState } from "react";

import { TRACK_PROPERTIES_LABELS as LABELS } from "../constants/labels";
import { useModalFocus } from "../hooks/useModalFocus";
import { PropertyRows } from "../services/library/PropertyRows";
import { TagService } from "../services/TagService";
import type { PropertyRow, TrackPropertiesDialogProps } from "../types/tags";
import { errorMessage } from "../utils/errorMessage";

/** Read-only facts about one track: its file, and where its title and artist come from. */
export function TrackPropertiesDialog({ trackId, onClose }: TrackPropertiesDialogProps) {
  const dialogRef = useRef<HTMLDivElement>(null);
  const [rows, setRows] = useState<PropertyRow[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    async function load() {
      try {
        const details = await TagService.details(trackId);
        if (current) {
          setRows(PropertyRows.from(details));
        }
      } catch (failure) {
        if (current) {
          setError(errorMessage(failure));
        }
      }
    }
    void load();
    return () => {
      current = false;
    };
  }, [trackId]);

  useModalFocus(dialogRef);

  return (
    <div className="dialog-backdrop">
      <div
        ref={dialogRef}
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="track-properties-heading"
        onKeyDown={(event) => event.key === "Escape" && onClose()}
      >
        <h2 id="track-properties-heading" className="dialog-heading">
          {LABELS.heading}
        </h2>
        <dl className="properties">
          {rows.map((row) => (
            <div key={row.label} className="property">
              <dt>{row.label}</dt>
              <dd dir="auto">{row.value}</dd>
            </div>
          ))}
        </dl>
        {error && (
          <p className="dialog-error" role="alert">
            {error}
          </p>
        )}
        <div className="dialog-actions">
          <button type="button" className="dialog-primary" onClick={onClose}>
            {LABELS.close}
          </button>
        </div>
      </div>
    </div>
  );
}
