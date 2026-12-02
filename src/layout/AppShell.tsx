import { PlayerBar } from "./PlayerBar";
import { QueueDrawer } from "./QueueDrawer";
import { Sidebar } from "./Sidebar";
import { ViewHeader } from "./ViewHeader";

export function AppShell() {
  return (
    <div className="app">
      <Sidebar />
      <main className="main">
        <ViewHeader />
      </main>
      <QueueDrawer />
      <PlayerBar />
    </div>
  );
}
