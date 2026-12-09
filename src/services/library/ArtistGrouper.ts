import { SORT_COLLATOR } from "../../constants/sort";
import type { Track } from "../../types/generated/Track";
import type { ArtistEntry, ArtistGroup, ArtistGrouping } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";

/** Groups tracks by artist, merging names equal after normalization (FR-006-11, FR-006-12). */
export class ArtistGrouper {
  group(tracks: readonly Track[]): ArtistGrouping {
    const groups = new Map<string, ArtistGroup>();
    let unknownCount = 0;
    for (const track of tracks) {
      const key = TextNormalizer.normalize(track.artist ?? "");
      if (key === "") {
        unknownCount += 1;
      } else {
        this.add(groups, key, (track.artist as string).trim());
      }
    }
    const artists = [...groups.values()].map((group) => this.toEntry(group));
    return { artists: artists.sort(ArtistGrouper.byCountThenName), unknownCount };
  }

  private add(groups: Map<string, ArtistGroup>, key: string, spelling: string): void {
    const group = groups.get(key) ?? { spellings: new Map(), count: 0 };
    group.count += 1;
    group.spellings.set(spelling, (group.spellings.get(spelling) ?? 0) + 1);
    groups.set(key, group);
  }

  private toEntry(group: ArtistGroup): ArtistEntry {
    const [name] = [...group.spellings.entries()].sort(ArtistGrouper.bySpellingUse)[0];
    return { name, count: group.count };
  }

  /** Most used first; equal use falls back to code-unit order so the choice ignores list order. */
  private static bySpellingUse(a: [string, number], b: [string, number]): number {
    return b[1] - a[1] || (a[0] < b[0] ? -1 : 1);
  }

  private static byCountThenName(a: ArtistEntry, b: ArtistEntry): number {
    return (
      b.count - a.count ||
      SORT_COLLATOR.compare(TextNormalizer.normalize(a.name), TextNormalizer.normalize(b.name))
    );
  }
}
