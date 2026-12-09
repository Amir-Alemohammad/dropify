import {
  AUDIO_FORMAT_LABELS,
  NAME_SOURCE_LABELS,
  TRACK_PROPERTIES_LABELS as LABELS,
} from "../../constants/labels";
import type { TrackDetails } from "../../types/generated/TrackDetails";
import type { PropertyRow } from "../../types/tags";
import { formatBytes } from "../../utils/formatBytes";

/** The lines of the Properties dialog (FR-006-6): file facts, then every name source. */
export class PropertyRows {
  static from(details: TrackDetails): PropertyRow[] {
    const { track } = details;
    return [
      { label: LABELS.path, value: details.abs_path },
      { label: LABELS.fileName, value: track.file_name },
      { label: LABELS.format, value: AUDIO_FORMAT_LABELS[track.format] },
      { label: LABELS.size, value: formatBytes(details.size) },
      { label: LABELS.bitrate, value: PropertyRows.bitrate(details.bitrate) },
      { label: LABELS.titleSource, value: NAME_SOURCE_LABELS[track.title_source] },
      { label: LABELS.artistSource, value: NAME_SOURCE_LABELS[track.artist_source] },
      { label: LABELS.tagTitle, value: PropertyRows.optional(details.tag_title) },
      { label: LABELS.tagArtist, value: PropertyRows.optional(details.tag_artist) },
      { label: LABELS.guessedTitle, value: PropertyRows.optional(details.guessed_title) },
      { label: LABELS.guessedArtist, value: PropertyRows.optional(details.guessed_artist) },
      { label: LABELS.overrideTitle, value: PropertyRows.optional(details.override_title) },
      { label: LABELS.overrideArtist, value: PropertyRows.optional(details.override_artist) },
    ];
  }

  private static bitrate(kbps: number | null): string {
    return kbps === null ? LABELS.unknown : LABELS.bitrateValue(kbps);
  }

  private static optional(text: string | null): string {
    return text ? text : LABELS.missing;
  }
}
