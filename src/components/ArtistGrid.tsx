import { useRef } from "react";

import { VIEW_HEADER_LABELS } from "../constants/labels";
import { useScrollMemory } from "../hooks/useScrollMemory";
import type { ArtistGridProps } from "../types/trackList";
import { BidiText } from "./BidiText";
import { Cover } from "./Cover";

/** The artist cards. It owns its scroll memory, so it works whenever the grid appears (library arrives, search clears). */
export function ArtistGrid({ artists, onOpen }: ArtistGridProps) {
  const scrollRef = useRef<HTMLDivElement>(null);
  useScrollMemory(scrollRef, "artists");

  return (
    <div className="list-wrap" ref={scrollRef}>
      <div className="artists">
        {artists.map((artist) => (
          <button
            key={artist.name}
            type="button"
            className="artist"
            onClick={() => onOpen(artist.name)}
          >
            <Cover label={artist.name} size="artist" />
            <BidiText className="artist-name" text={artist.name} tooltip={artist.name} />
            <span className="artist-meta">{VIEW_HEADER_LABELS.trackCount(artist.count)}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
