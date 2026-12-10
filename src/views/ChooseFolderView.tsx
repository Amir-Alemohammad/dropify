import { BidiText } from "../components/BidiText";
import { Icon } from "../components/Icon";
import { CHOOSE_FOLDER_LABELS as LABELS } from "../constants/labels";
import { useFolderChoice } from "../hooks/useFolderChoice";
import { useLibraryStore } from "../state/useLibraryStore";
import type { ChooseFolderViewProps } from "../types/viewComponents";
import { formatScanProgress } from "../utils/formatScanProgress";

/**
 * Shown when the watched folder is missing: names it and opens the native picker (FR-002-1).
 * The button stays disabled until the picker closes and the chosen folder's first scan ends.
 */
export function ChooseFolderView({ picker }: ChooseFolderViewProps) {
  const folder = useLibraryStore((state) => state.folder);
  const progress = useLibraryStore((state) => state.progress);
  const { phase, failure, choose } = useFolderChoice(picker);

  return (
    <section className="choose-folder" aria-labelledby="choose-folder-title">
      <Icon name="folder" size={32} />
      <h2 id="choose-folder-title" className="t-view-title">
        Your music folder is missing
      </h2>
      {folder && <BidiText as="p" className="choose-folder-path" text={folder.path} />}
      <p className="t-secondary">Choose the folder Dropify should watch for music.</p>
      <button
        type="button"
        className="folder-button"
        disabled={phase !== "idle"}
        onClick={() => void choose()}
      >
        {phase === "scanning" ? LABELS.scanning : LABELS.choose}
      </button>
      {phase === "scanning" && progress && (
        <p role="status" className="t-secondary">
          {formatScanProgress(progress)}
        </p>
      )}
      {failure && (
        <p role="alert" className="folder-error">
          {failure}
        </p>
      )}
    </section>
  );
}
