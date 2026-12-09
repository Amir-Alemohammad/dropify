import { SORT_COLLATOR } from "../../constants/sort";
import type { Track } from "../../types/generated/Track";
import type { ArtistEntry, ArtistGrouping } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";

interface Group {
  key: string;
  spellings: Map<string, number>;
  count: number;
}

/** Groups tracks by artist, merging names equal after normalization (FR-006-11, FR-006-12). */
export class ArtistGrouper {
  group(tracks: readonly Track[]): ArtistGrouping {
    const groups = new Map<string, Group>();
    let unknownCount = 0;
    for (const track of tracks) {
      const key = TextNormalizer.normalize(track.artist ?? "");
      if (key === "") {
        unknownCount += 1;
      } else {
        this.add(groups, key, track.artist as string);
      }
    }
    const artists = [...groups.values()].map((group) => this.toEntry(group));
    return { artists: artists.sort(ArtistGrouper.byCountThenName), unknownCount };
  }

  private add(groups: Map<string, Group>, key: string, spelling: string): void {
    const group = groups.get(key) ?? { key, spellings: new Map(), count: 0 };
    group.count += 1;
    group.spellings.set(spelling, (group.spellings.get(spelling) ?? 0) + 1);
    groups.set(key, group);
  }

  private toEntry(group: Group): ArtistEntry {
    let name = "";
    let best = 0;
    for (const [spelling, uses] of group.spellings) {
      if (uses > best) {
        name = spelling;
        best = uses;
      }
    }
    return { name, count: group.count };
  }

  private static byCountThenName(a: ArtistEntry, b: ArtistEntry): number {
    return (
      b.count - a.count ||
      SORT_COLLATOR.compare(TextNormalizer.normalize(a.name), TextNormalizer.normalize(b.name))
    );
  }
}
