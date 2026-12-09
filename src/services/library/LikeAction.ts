import { PlaylistService } from "../PlaylistService";
import type { TrackId } from "../../types/generated/TrackId";
import { MenuActionRunner } from "./MenuActionRunner";

/** Flips a track's like. The new state arrives on `library:changed`, so nothing is kept here. */
export class LikeAction {
  static toggle(id: TrackId): Promise<boolean> {
    return MenuActionRunner.run(() => PlaylistService.toggleLike(id));
  }
}
