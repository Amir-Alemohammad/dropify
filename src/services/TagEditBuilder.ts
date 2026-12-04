import type { TagEdit } from "../types/generated/TagEdit";
import type { TrackDetails } from "../types/generated/TrackDetails";
import type { TagFields } from "../types/tags";

/**
 * Turns what the user typed into a `TagEdit`. The form is prefilled with the displayed values,
 * so only a changed field becomes an override; an untouched field keeps its existing override
 * (or none), which keeps tag, guess and file-name values from being frozen as overrides.
 */
export class TagEditBuilder {
  /** The displayed title and artist, as the form starts. */
  static initialFields(details: TrackDetails): TagFields {
    return { title: details.track.title ?? "", artist: details.track.artist ?? "" };
  }

  static isUnchanged(details: TrackDetails, fields: TagFields): boolean {
    const initial = TagEditBuilder.initialFields(details);
    return fields.title === initial.title && fields.artist === initial.artist;
  }

  static build(details: TrackDetails, fields: TagFields, writeToFile: boolean): TagEdit {
    const initial = TagEditBuilder.initialFields(details);
    return {
      track_id: details.track.id,
      title: TagEditBuilder.field(fields.title, initial.title, details.override_title),
      artist: TagEditBuilder.field(fields.artist, initial.artist, details.override_artist),
      write_to_file: writeToFile,
    };
  }

  private static field(typed: string, initial: string, existing: string | null): string | null {
    return typed === initial ? existing : TagEditBuilder.blankToNull(typed);
  }

  private static blankToNull(text: string): string | null {
    const trimmed = text.trim();
    return trimmed === "" ? null : trimmed;
  }
}
