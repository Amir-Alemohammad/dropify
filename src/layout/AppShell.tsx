import { useLibraryStore } from "../state/useLibraryStore";
import { ChooseFolderView } from "../views/ChooseFolderView";
import { PlayerBar } from "./PlayerBar";
import { QueueDrawer } from "./QueueDrawer";
import { Sidebar } from "./Sidebar";
import { Toast } from "./Toast";
import { ViewHeader } from "./ViewHeader";

export function AppShell() {
  const folderMissing = useLibraryStore((state) => state.folder?.exists === false);

  return (
    <div className="app">
      <Sidebar />
      <main className="main">{folderMissing ? <ChooseFolderView /> : <ViewHeader />}</main>
      <QueueDrawer />
      <PlayerBar />
      <Toast />
    </div>
  );
}
