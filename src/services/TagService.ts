import type { TagEdit } from "../types/generated/TagEdit";
import type { Track } from "../types/generated/Track";
import type { TrackDetails } from "../types/generated/TrackDetails";
import type { TrackId } from "../types/generated/TrackId";
import { TauriBridge } from "./TauriBridge";

/** Commands of the names-and-tags core. A saved or reset track also arrives through `library:changed`. */
export class TagService {
  static details(id: TrackId): Promise<TrackDetails> {
    return TauriBridge.invoke<TrackDetails>("get_track_details", { id });
  }

  static save(edit: TagEdit): Promise<Track> {
    return TauriBridge.invoke<Track>("save_tag_edit", { edit });
  }

  static reset(id: TrackId): Promise<Track> {
    return TauriBridge.invoke<Track>("reset_tag_edit", { id });
  }
}
