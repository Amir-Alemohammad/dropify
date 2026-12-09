import type { TrackId } from "./generated/TrackId";

export interface TagEditorDialogProps {
  trackId: TrackId;
  onClose: () => void;
}

export interface GuessedHintProps {
  /** Shown only when the field's current source is a filename guess. */
  visible: boolean;
}

/** The two editable fields as typed; blank text becomes null when saved. */
export interface TagFields {
  title: string;
  artist: string;
}

export interface TrackPropertiesDialogProps {
  trackId: TrackId;
  onClose: () => void;
}

/** One label and value of the Properties list. */
export interface PropertyRow {
  label: string;
  value: string;
}
