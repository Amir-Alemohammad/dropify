import { PlayerBar } from "./PlayerBar";
import { Sidebar } from "./Sidebar";
import { ViewHeader } from "./ViewHeader";

export function AppShell() {
  return (
    <>
      <Sidebar />
      <main>
        <ViewHeader />
        <p>Content</p>
      </main>
      <PlayerBar />
    </>
  );
}
