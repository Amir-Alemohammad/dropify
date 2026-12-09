import { useEffect, useState } from "react";

import { DIALOG_HEADING_IDS, TRACK_PROPERTIES_LABELS as LABELS } from "../constants/labels";
import { PropertyRows } from "../services/library/PropertyRows";
import { TagService } from "../services/TagService";
import type { PropertyRow, TrackPropertiesDialogProps } from "../types/tags";
import { errorMessage } from "../utils/errorMessage";
import { ModalDialog } from "./ModalDialog";

/** Read-only facts about one track: its file, and where its title and artist come from. */
export function TrackPropertiesDialog({ trackId, onClose }: TrackPropertiesDialogProps) {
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

  return (
    <ModalDialog labelledBy={DIALOG_HEADING_IDS.trackProperties} onEscape={onClose} wide>
      <h2 id={DIALOG_HEADING_IDS.trackProperties} className="dialog-heading">
        {LABELS.heading}
      </h2>
      {rows.length === 0 && !error && (
        <p className="t-secondary" role="status">
          {LABELS.loading}
        </p>
      )}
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
    </ModalDialog>
  );
}
