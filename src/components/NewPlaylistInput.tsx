import { type KeyboardEvent, useState } from "react";

import { PLAYLIST_LABELS } from "../constants/labels";
import { PlaylistNameRules } from "../services/PlaylistNameRules";
import { PlaylistService } from "../services/PlaylistService";
import type { NewPlaylistInputProps } from "../types/playlist";
import { errorMessage } from "../utils/errorMessage";

/** An inline field that creates a playlist: Enter or Create makes it, Esc cancels, the core's refusal shows below. */
export function NewPlaylistInput({ onCreated, onCancel }: NewPlaylistInputProps) {
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const valid = PlaylistNameRules.isValid(name);

  async function create(): Promise<void> {
    if (!valid || busy) {
      return;
    }
    setBusy(true);
    try {
      const playlist = await PlaylistService.create(PlaylistNameRules.clean(name));
      await onCreated(playlist);
    } catch (failure) {
      setError(errorMessage(failure));
      setBusy(false);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") {
      event.preventDefault();
      void create();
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
          onChange={(event) => {
            setName(event.target.value);
            setError(null);
          }}
          onKeyDown={onKeyDown}
        />
        <button type="button" disabled={!valid || busy} onClick={() => void create()}>
          {PLAYLIST_LABELS.create}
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
