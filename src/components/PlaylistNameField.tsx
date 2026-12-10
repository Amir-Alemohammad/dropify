import { type KeyboardEvent, useState } from "react";

import { PLAYLIST_LABELS } from "../constants/labels";
import { PlaylistNameRules } from "../services/PlaylistNameRules";
import type { PlaylistNameFieldProps } from "../types/playlist";
import { errorMessage } from "../utils/errorMessage";

/** An inline name field: Enter or the button saves, Esc cancels, the core's refusal shows below. */
export function PlaylistNameField({
  initialName = "",
  submitLabel,
  onSubmit,
  onCancel,
}: PlaylistNameFieldProps) {
  const [name, setName] = useState(initialName);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const valid = PlaylistNameRules.isValid(name);

  async function submit(): Promise<void> {
    if (!valid || busy) {
      return;
    }
    setBusy(true);
    try {
      await onSubmit(PlaylistNameRules.clean(name));
    } catch (failure) {
      setError(errorMessage(failure));
      setBusy(false);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") {
      event.preventDefault();
      void submit();
    } else if (event.key === "Escape") {
      // Only the field closes; a menu or shortcut behind it never sees the key.
      event.stopPropagation();
      onCancel();
    }
  }

  return (
    <div className="new-playlist">
      <div className="new-playlist__row">
        <input
          type="text"
          dir="auto"
          autoFocus
          aria-label={PLAYLIST_LABELS.nameLabel}
          placeholder={PLAYLIST_LABELS.namePlaceholder}
          value={name}
          onFocus={(event) => event.currentTarget.select()}
          onChange={(event) => {
            setName(event.target.value);
            setError(null);
          }}
          onKeyDown={onKeyDown}
        />
        <button type="button" disabled={!valid || busy} onClick={() => void submit()}>
          {submitLabel}
        </button>
        <button type="button" onClick={onCancel}>
          {PLAYLIST_LABELS.cancel}
        </button>
      </div>
      {error && (
        <p className="new-playlist__error" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
