import type { Track } from "../../../../types/generated/Track";
import { makeTrack } from "../trackFixture";

const PERSIAN_WORDS = [
  "پیشرو",
  "بهار",
  "دلتنگی",
  "شب",
  "عشق",
  "تهران",
  "کوچه",
  "باران",
  "ستاره",
  "خانه",
];
const ENGLISH_WORDS = [
  "midnight",
  "river",
  "Example",
  "golden",
  "echo",
  "summer",
  "city",
  "Example",
  "dream",
  "wolf",
];
const LCG_MULTIPLIER = 1_664_525;
const LCG_INCREMENT = 1_013_904_223;
const LCG_MODULUS = 2 ** 32;

/** Deterministic mix of Persian and English tracks; same seed, same library. */
export class TrackGenerator {
  private state: number;

  constructor(seed = 1) {
    this.state = seed;
  }

  generate(count: number): Track[] {
    return Array.from({ length: count }, (_, index) => this.track(index + 1));
  }

  private track(id: number): Track {
    const persian = id % 2 === 0;
    const words = persian ? PERSIAN_WORDS : ENGLISH_WORDS;
    const title = `${this.pick(words)} ${this.pick(words)}`;
    const artist = `${this.pick(words)} ${this.pick(words)}`;
    return makeTrack(id, {
      title,
      artist,
      album: id % 3 === 0 ? this.pick(words) : null,
      file_name: `${artist.replace(" ", "_")} - ${title.replace(" ", "_")}.mp3`,
    });
  }

  private pick(words: readonly string[]): string {
    this.state = (this.state * LCG_MULTIPLIER + LCG_INCREMENT) % LCG_MODULUS;
    return words[this.state % words.length];
  }
}

export function generateTracks(count: number, seed = 1): Track[] {
  return new TrackGenerator(seed).generate(count);
}
