import { useEffect, useMemo, useRef, useState } from "react";

import { TAG_EDITOR_ARTIST_LIST_ID, TAG_EDITOR_LABELS as LABELS } from "../constants/labels";
import { useModalFocus } from "../hooks/useModalFocus";
import { TagEditBuilder } from "../services/TagEditBuilder";
import { TagService } from "../services/TagService";
import { LibrarySelectors } from "../state/librarySelectors";
import { useLibraryStore } from "../state/useLibraryStore";
import type { TrackDetails } from "../types/generated/TrackDetails";
import type { TagEditorDialogProps, TagFields } from "../types/tags";
import { errorMessage } from "../utils/errorMessage";

import { GuessedHint } from "./GuessedHint";

/** Modal editor for one track's title and artist, with optional write into the file. */
export function TagEditorDialog({ trackId, onClose }: TagEditorDialogProps) {
  const dialogRef = useRef<HTMLDivElement>(null);
  const titleRef = useRef<HTMLInputElement>(null);
  const [details, setDetails] = useState<TrackDetails | null>(null);
  const [fields, setFields] = useState<TagFields>({ title: "", artist: "" });
  const [writeToFile, setWriteToFile] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const tracksById = useLibraryStore((state) => state.tracksById);
  const artists = useMemo(() => LibrarySelectors.artistNames({ tracksById }), [tracksById]);

  useEffect(() => {
    let current = true;
    TagService.details(trackId)
      .then((loaded) => {
        if (current) {
          setDetails(loaded);
          setFields(TagEditBuilder.initialFields(loaded));
        }
      })
      .catch((failure) => current && setError(errorMessage(failure)));
    return () => {
      current = false;
    };
  }, [trackId]);

  useModalFocus(dialogRef);
  useEffect(() => {
    if (details) {
      titleRef.current?.focus();
    }
  }, [details]);

  async function run(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    try {
      await action();
      onClose();
    } catch (failure) {
      setError(errorMessage(failure));
      setBusy(false);
    }
  }

  function save() {
    if (!details) {
      return;
    }
    if (!writeToFile && TagEditBuilder.isUnchanged(details, fields)) {
      onClose();
      return;
    }
    const edit = TagEditBuilder.build(details, fields, writeToFile);
    if (writeToFile && TagEditBuilder.hasNoFields(edit)) {
      setError(LABELS.nothingToWrite);
      return;
    }
    void run(() => TagService.save(edit));
  }

  function cancel() {
    if (!busy) {
      onClose();
    }
  }

  const track = details?.track;

  return (
    <div className="dialog-backdrop">
      <div
        ref={dialogRef}
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="tag-editor-heading"
        onKeyDown={(event) => event.key === "Escape" && cancel()}
      >
        <h2 id="tag-editor-heading" className="dialog-heading">
          {LABELS.heading}
        </h2>
        <label className="dialog-field">
          {LABELS.rawFileName}
          <input dir="auto" readOnly value={track?.file_name ?? ""} />
        </label>
        <label className="dialog-field">
          <span>
            {LABELS.title} <GuessedHint visible={track?.title_source === "Guess"} />
          </span>
          <input
            ref={titleRef}
            dir="auto"
            value={fields.title}
            disabled={!details}
            onChange={(event) => setFields({ ...fields, title: event.target.value })}
          />
        </label>
        <label className="dialog-field">
          <span>
            {LABELS.artist}{" "}
            <GuessedHint visible={track?.artist !== null && track?.artist_source === "Guess"} />
          </span>
          <input
            dir="auto"
            list={TAG_EDITOR_ARTIST_LIST_ID}
            value={fields.artist}
            disabled={!details}
            onChange={(event) => setFields({ ...fields, artist: event.target.value })}
          />
        </label>
        <datalist id={TAG_EDITOR_ARTIST_LIST_ID}>
          {artists.map((name) => (
            <option key={name} value={name} />
          ))}
        </datalist>
        <label className="dialog-check">
          <input
            type="checkbox"
            checked={writeToFile}
            onChange={(event) => setWriteToFile(event.target.checked)}
          />
          {LABELS.writeToFile}
        </label>
        {error && (
          <p className="dialog-error" role="alert">
            {error}
          </p>
        )}
        <div className="dialog-actions">
          <button
            type="button"
            disabled={busy || !details}
            onClick={() => void run(() => TagService.reset(trackId))}
          >
            {LABELS.reset}
          </button>
          <button type="button" disabled={busy} onClick={cancel}>
            {LABELS.cancel}
          </button>
          <button
            type="button"
            className="dialog-primary"
            disabled={busy || !details}
            onClick={save}
          >
            {busy ? LABELS.saving : LABELS.save}
          </button>
        </div>
      </div>
    </div>
  );
}
