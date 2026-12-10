import { useState } from "react";

import { TauriFolderPicker } from "../services/TauriFolderPicker";
import { useLibraryStore } from "../state/useLibraryStore";
import type { ChooseFolderPhase, FolderPicker } from "../types/library";
import type { FolderChoice } from "../types/settings";
import { errorMessage } from "../utils/errorMessage";

const defaultPicker: FolderPicker = new TauriFolderPicker();

/** The pick-a-folder flow: opens the picker, then has the library switch to (and scan) the choice. */
export function useFolderChoice(picker: FolderPicker = defaultPicker): FolderChoice {
  const chooseFolder = useLibraryStore((state) => state.chooseFolder);
  const [failure, setFailure] = useState<string | null>(null);
  const [phase, setPhase] = useState<ChooseFolderPhase>("idle");

  async function choose() {
    setFailure(null);
    setPhase("picking");
    try {
      const path = await picker.pick();
      if (path) {
        setPhase("scanning");
        await chooseFolder(path);
      }
    } catch (error) {
      setFailure(errorMessage(error));
    } finally {
      setPhase("idle");
    }
  }

  return { phase, failure, choose };
}
