import { useMemo, useRef } from "react";

import { Cover } from "../components/Cover";
import { EmptyState } from "../components/EmptyState";
import { BidiText } from "../components/BidiText";
import { VIEW_HEADER_LABELS } from "../constants/labels";
import { useScrollMemory } from "../hooks/useScrollMemory";
import { useLibraryTracks } from "../hooks/useLibraryTracks";
import { ViewHeader } from "../layout/ViewHeader";
import { ArtistGrouper } from "../services/library/ArtistGrouper";
import { TextNormalizer } from "../services/library/TextNormalizer";
import { useUiStore } from "../state/useUiStore";

/** Every artist as a card; clicking one opens that artist's tracks (FR-006-11). */
export function ArtistsView() {
  const library = useLibraryTracks();
  const listRef = useRef<HTMLDivElement>(null);
  useScrollMemory(listRef, "artists");
  const query = useUiStore((state) => state.query);
  const openArtist = useUiStore((state) => state.openArtist);

  const grouping = useMemo(() => new ArtistGrouper().group(library), [library]);
  const artists = useMemo(() => {
    const key = TextNormalizer.normalize(query);
    return grouping.artists.filter((artist) => TextNormalizer.normalize(artist.name).includes(key));
  }, [grouping, query]);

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
        <div className="list-wrap" ref={listRef}>
          <div className="artists">
            {artists.map((artist) => (
              <button
                key={artist.name}
                type="button"
                className="artist"
                onClick={() => openArtist(artist.name)}
              >
                <Cover label={artist.name} size="artist" />
                <BidiText className="artist-name" text={artist.name} tooltip={artist.name} />
                <span className="artist-meta">{VIEW_HEADER_LABELS.trackCount(artist.count)}</span>
              </button>
            ))}
          </div>
        </div>
      )}
    </>
  );
}
