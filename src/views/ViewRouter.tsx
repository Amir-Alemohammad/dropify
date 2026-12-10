import { useUiStore } from "../state/useUiStore";
import { ArtistsView } from "./ArtistsView";
import { SettingsView } from "./SettingsView";
import { TracksView } from "./TracksView";

/** Shows the open view. */
export function ViewRouter() {
  const view = useUiStore((state) => state.view);
  const playlistId = useUiStore((state) => state.playlistId);
  if (view === "settings") {
    return <SettingsView />;
  }
  if (view === "artists") {
    return <ArtistsView />;
  }
  // Keyed, so opening another playlist starts a fresh list (scroll at the top, no leftover state).
  return <TracksView key={view === "playlist" ? playlistId : view} view={view} />;
}
