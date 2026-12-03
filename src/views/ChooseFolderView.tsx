import { useState } from "react";

import { BidiText } from "../components/BidiText";
import { Icon } from "../components/Icon";
import { TauriFolderPicker } from "../services/TauriFolderPicker";
import { useLibraryStore } from "../state/useLibraryStore";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";
import type { FolderPicker } from "../types/library";

const defaultPicker: FolderPicker = new TauriFolderPicker();

/** Shown when the watched folder is missing: names it and opens the native picker (FR-002-1). */
export function ChooseFolderView({ picker = defaultPicker }: { picker?: FolderPicker }) {
  const folder = useLibraryStore((state) => state.folder);
  const chooseFolder = useLibraryStore((state) => state.chooseFolder);
  const [failure, setFailure] = useState<string | null>(null);

  async function choose() {
    setFailure(null);
    try {
      const path = await picker.pick();
      if (path) {
        await chooseFolder(path);
      }
    } catch (error) {
      setFailure((error as AppErrorPayload).message);
    }
  }

  return (
    <section className="choose-folder" aria-labelledby="choose-folder-title">
      <Icon name="folder" size={32} />
      <h2 id="choose-folder-title" className="t-view-title">
        Your music folder is missing
      </h2>
      {folder && <BidiText as="p" className="choose-folder-path" text={folder.path} />}
      <p className="t-secondary">Choose the folder Dropify should watch for music.</p>
      <button type="button" className="folder-button" onClick={() => void choose()}>
        Choose folder
      </button>
      {failure && (
        <p role="alert" className="folder-error">
          {failure}
        </p>
      )}
    </section>
  );
}
