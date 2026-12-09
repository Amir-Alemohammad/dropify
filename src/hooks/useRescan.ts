import { useLibraryStore } from "../state/useLibraryStore";
import { useUiStore } from "../state/useUiStore";
import { errorMessage } from "../utils/errorMessage";
import { rescanMessage } from "../utils/rescanMessage";

/** Rescans the library and toasts the outcome ("No new files" / "N new files"); shared by every Rescan control. */
export function useRescan(): { scanning: boolean; rescan: () => Promise<void> } {
  const scanning = useLibraryStore((state) => state.scanning);
  const rescanLibrary = useLibraryStore((state) => state.rescan);
  const showToast = useUiStore((state) => state.showToast);

  async function rescan() {
    try {
      showToast(rescanMessage(await rescanLibrary()));
    } catch (error) {
      showToast(errorMessage(error));
    }
  }

  return { scanning, rescan };
}
