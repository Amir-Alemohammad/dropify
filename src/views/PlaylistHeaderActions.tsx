import { useEffect, useRef, useState } from "react";

import { ConfirmInline } from "../components/ConfirmInline";
import { PlaylistNameField } from "../components/PlaylistNameField";
import { ViewPlayButtons } from "../components/ViewPlayButtons";
import { PLAYLIST_LABELS } from "../constants/labels";
import { MenuActionRunner } from "../services/library/MenuActionRunner";
import { PlaylistService } from "../services/PlaylistService";
import { useUiStore } from "../state/useUiStore";
import type { HeaderMode, PlaylistHeaderActionsProps } from "../types/playlist";

/** The playlist header's buttons: Play, Shuffle, Rename (in place) and Delete (after an inline question). */
export function PlaylistHeaderActions({ playlist, context }: PlaylistHeaderActionsProps) {
  const [mode, setMode] = useState<HeaderMode>("idle");
  const renameRef = useRef<HTMLButtonElement>(null);
  const deleteRef = useRef<HTMLButtonElement>(null);

  /** The button that opened the field or question, which gets focus back once the buttons return. */
  const opener = useRef<HeaderMode>("idle");

  useEffect(() => {
    if (mode === "idle" && opener.current !== "idle") {
      (opener.current === "rename" ? renameRef : deleteRef).current?.focus();
      opener.current = "idle";
    }
  }, [mode]);

  function close(from: HeaderMode): void {
    opener.current = from;
    setMode("idle");
  }

  async function rename(name: string): Promise<void> {
    await PlaylistService.rename(playlist.id, name);
    close("rename");
  }

  async function remove(): Promise<void> {
    if (await MenuActionRunner.run(() => PlaylistService.delete(playlist.id))) {
      useUiStore.getState().showView("all");
    } else {
      close("delete");
    }
  }

  if (mode === "rename") {
    return (
      <PlaylistNameField
        initialName={playlist.name}
        submitLabel={PLAYLIST_LABELS.save}
        onSubmit={rename}
        onCancel={() => close("rename")}
      />
    );
  }
  if (mode === "delete") {
    return (
      <ConfirmInline
        message={PLAYLIST_LABELS.confirmDelete(playlist.name)}
        confirmLabel={PLAYLIST_LABELS.yes}
        cancelLabel={PLAYLIST_LABELS.no}
        onConfirm={() => void remove()}
        onCancel={() => close("delete")}
      />
    );
  }
  return (
    <>
      <ViewPlayButtons context={context} />
      <button ref={renameRef} type="button" className="btn ghost" onClick={() => setMode("rename")}>
        {PLAYLIST_LABELS.rename}
      </button>
      <button ref={deleteRef} type="button" className="btn ghost" onClick={() => setMode("delete")}>
        {PLAYLIST_LABELS.delete}
      </button>
    </>
  );
}
