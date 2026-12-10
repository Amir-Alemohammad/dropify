import { useState } from "react";

import { WATCH_LABELS } from "../constants/labels";
import { useLibraryStore } from "../state/useLibraryStore";
import { useUiStore } from "../state/useUiStore";
import type { FolderStatus } from "../types/generated/FolderStatus";
import { errorMessage } from "../utils/errorMessage";

/** Head of the folder box (FR-004-8): a pulsing dot while watching, else the reason and a Retry button. */
export function FolderWatchStatus({ folder }: { folder: FolderStatus }) {
  const chooseFolder = useLibraryStore((state) => state.chooseFolder);
  const showToast = useUiStore((state) => state.showToast);
  const [retrying, setRetrying] = useState(false);

  async function retry() {
    setRetrying(true);
    try {
      await chooseFolder(folder.path);
    } catch (error) {
      showToast(errorMessage(error));
    } finally {
      setRetrying(false);
    }
  }

  if (folder.watching) {
    return (
      <p className="watch-status">
        <span className="watch-pulse" aria-hidden="true" />
        {WATCH_LABELS.watching}
      </p>
    );
  }
  return (
    <div className="watch-status watch-status--off">
      <p className="watch-off-title">{WATCH_LABELS.notWatching}</p>
      {folder.watch_error && <p className="watch-reason t-secondary">{folder.watch_error}</p>}
      <button
        type="button"
        className="folder-button"
        disabled={retrying}
        onClick={() => void retry()}
      >
        {retrying ? WATCH_LABELS.retrying : WATCH_LABELS.retry}
      </button>
    </div>
  );
}
