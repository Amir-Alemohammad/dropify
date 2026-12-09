import { useShortcuts } from "../hooks/useShortcuts";
import { useLibraryStore } from "../state/useLibraryStore";
import { ChooseFolderView } from "../views/ChooseFolderView";
import { LoadErrorView } from "../views/LoadErrorView";
import { ViewRouter } from "../views/ViewRouter";
import { PlayerBar } from "./PlayerBar";
import { QueueDrawer } from "./QueueDrawer";
import { Sidebar } from "./Sidebar";
import { Toast } from "./Toast";

export function AppShell() {
  useShortcuts();
  const folderMissing = useLibraryStore((state) => state.folder?.exists === false);
  const loadError = useLibraryStore((state) => state.loadError);

  let content = <ViewRouter />;
  if (loadError) {
    content = <LoadErrorView error={loadError} />;
  } else if (folderMissing) {
    content = <ChooseFolderView />;
  }

  return (
    <div className="app">
      <Sidebar />
      <main className="main">{content}</main>
      <QueueDrawer />
      <PlayerBar />
      <Toast />
    </div>
  );
}
