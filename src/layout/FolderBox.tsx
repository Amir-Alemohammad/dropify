import { BidiText } from "../components/BidiText";
import { FORMAT_LABELS } from "../constants/library";
import { useLibraryStore } from "../state/useLibraryStore";
import { useUiStore } from "../state/useUiStore";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";
import { formatScanTime } from "../utils/formatScanTime";
import { rescanMessage } from "../utils/rescanMessage";

/** Sidebar box: watched folder, counts, last scan time and the Rescan button. */
export function FolderBox() {
  const folder = useLibraryStore((state) => state.folder);
  const trackCount = useLibraryStore((state) => state.order.length);
  const scanning = useLibraryStore((state) => state.scanning);
  const rescan = useLibraryStore((state) => state.rescan);
  const showToast = useUiStore((state) => state.showToast);

  if (!folder?.exists) {
    return null;
  }

  async function rescanAndReport() {
    try {
      showToast(rescanMessage(await rescan()));
    } catch (error) {
      showToast((error as AppErrorPayload).message);
    }
  }

  return (
    <section className="folder-box" aria-label="Music folder">
      <BidiText className="folder-path" text={folder.path} />
      <p className="t-secondary">{trackCount} tracks</p>
      <ul className="folder-formats">
        {folder.counts_by_format.map(([format, count]) => (
          <li key={format}>
            {FORMAT_LABELS[format]} {count}
          </li>
        ))}
      </ul>
      <p className="t-secondary">{formatScanTime(folder.last_scan_at)}</p>
      <button
        type="button"
        className="folder-button"
        disabled={scanning}
        onClick={() => void rescanAndReport()}
      >
        {scanning ? "Scanning…" : "Rescan"}
      </button>
    </section>
  );
}
