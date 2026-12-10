import { useShortcuts } from "../hooks/useShortcuts";
import { useLibraryStore } from "../state/useLibraryStore";
import { useUiStore } from "../state/useUiStore";
import { ChooseFolderView } from "../views/ChooseFolderView";
import { LoadErrorView } from "../views/LoadErrorView";
import { SettingsView } from "../views/SettingsView";
import { ViewRouter } from "../views/ViewRouter";
import { PlayerBar } from "./PlayerBar";
import { QueueDrawer } from "./QueueDrawer";
import { Sidebar } from "./Sidebar";
import { Toast } from "./Toast";

export function AppShell() {
  useShortcuts();
  const folderMissing = useLibraryStore((state) => state.folder?.exists === false);
  const loadError = useLibraryStore((state) => state.loadError);

  const settingsOpen = useUiStore((state) => state.view === "settings");

  // Settings stays reachable without a library: it can choose the folder and change the rest.
  let content = <ViewRouter />;
  if (settingsOpen) {
    content = <SettingsView />;
  } else if (loadError) {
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
