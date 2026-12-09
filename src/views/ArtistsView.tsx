import { useMemo } from "react";

import { ArtistGrid } from "../components/ArtistGrid";
import { EmptyState } from "../components/EmptyState";
import { VIEW_HEADER_LABELS } from "../constants/labels";
import { useLibraryTracks } from "../hooks/useLibraryTracks";
import { ViewHeader } from "../layout/ViewHeader";
import { ArtistFilter } from "../services/library/ArtistFilter";
import { ArtistGrouper } from "../services/library/ArtistGrouper";
import { useUiStore } from "../state/useUiStore";

/** Every artist as a card; clicking one opens that artist's tracks (FR-006-11). */
export function ArtistsView() {
  const library = useLibraryTracks();
  const query = useUiStore((state) => state.query);
  const openArtist = useUiStore((state) => state.openArtist);

  const grouping = useMemo(() => new ArtistGrouper().group(library), [library]);
  const filter = useMemo(() => new ArtistFilter(grouping.artists), [grouping]);
  const artists = useMemo(() => filter.filter(query), [filter, query]);

  const subtitle = [
    VIEW_HEADER_LABELS.artistCount(artists.length),
    VIEW_HEADER_LABELS.withoutArtist(grouping.unknownCount),
  ].join(" · ");

  return (
    <>
      <ViewHeader route="artists" subtitle={subtitle} />
      {artists.length === 0 ? (
        <EmptyState route="artists" query={query} />
      ) : (
        <ArtistGrid artists={artists} onOpen={openArtist} />
      )}
    </>
  );
}
