import { useUiStore } from "../state/useUiStore";
import { ArtistsView } from "./ArtistsView";
import { TracksView } from "./TracksView";

/** Shows the open view. */
export function ViewRouter() {
  const view = useUiStore((state) => state.view);
  return view === "artists" ? <ArtistsView /> : <TracksView view={view} />;
}
