import { IconButton } from "../components/IconButton";
import { VIEW_HEADER_LABELS } from "../constants/labels";
import { useNarrowWindow } from "../hooks/useNarrowWindow";
import { useRescan } from "../hooks/useRescan";
import { useLibraryStore } from "../state/useLibraryStore";

/** Rescan for narrow windows, where the sidebar folder box is hidden; draws nothing otherwise. */
export function NarrowRescanButton() {
  const narrow = useNarrowWindow();
  const folderExists = useLibraryStore((state) => state.folder?.exists === true);
  const { scanning, rescan } = useRescan();

  if (!narrow || !folderExists) {
    return null;
  }
  return (
    <IconButton
      icon="refresh"
      label={VIEW_HEADER_LABELS.rescan}
      disabled={scanning}
      onClick={() => void rescan()}
    />
  );
}
