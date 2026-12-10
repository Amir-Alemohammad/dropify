import { BidiText } from "../../components/BidiText";
import { SettingsSection } from "../../components/SettingsSection";
import { SETTINGS_LABELS as LABELS } from "../../constants/labels";
import { useFolderChoice } from "../../hooks/useFolderChoice";
import { useLibraryStore } from "../../state/useLibraryStore";
import type { MusicFolderSectionProps } from "../../types/settings";

/** The watched folder and the button that switches it (through choose_folder). */
export function MusicFolderSection({ picker }: MusicFolderSectionProps) {
  const folder = useLibraryStore((state) => state.folder);
  const { phase, failure, choose } = useFolderChoice(picker);

  return (
    <SettingsSection id="folder" heading={LABELS.sections.folder}>
      {folder && <BidiText as="p" className="settings-path" text={folder.path} />}
      <button
        type="button"
        className="folder-button"
        disabled={phase !== "idle"}
        onClick={() => void choose()}
      >
        {phase === "scanning" ? LABELS.scanning : LABELS.chooseFolder}
      </button>
      {failure && (
        <p role="alert" className="folder-error">
          {failure}
        </p>
      )}
    </SettingsSection>
  );
}
