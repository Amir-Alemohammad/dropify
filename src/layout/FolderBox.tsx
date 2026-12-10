import { BidiText } from "../components/BidiText";
import { SCAN_LABELS } from "../constants/labels";
import { FORMAT_LABELS } from "../constants/library";
import { FolderWatchStatus } from "./FolderWatchStatus";
import { useRescan } from "../hooks/useRescan";
import { useLibraryStore } from "../state/useLibraryStore";
import { formatScanTime } from "../utils/formatScanTime";

/** Sidebar box: watched folder, counts, last scan time and the Rescan button. */
export function FolderBox() {
  const folder = useLibraryStore((state) => state.folder);
  const trackCount = useLibraryStore((state) => state.order.length);
  const { scanning, rescan } = useRescan();

  if (!folder?.exists) {
    return null;
  }

  return (
    <section className="folder-box" aria-label="Music folder">
      <FolderWatchStatus folder={folder} />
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
        onClick={() => void rescan()}
      >
        {scanning ? SCAN_LABELS.scanning : SCAN_LABELS.rescan}
      </button>
    </section>
  );
}
