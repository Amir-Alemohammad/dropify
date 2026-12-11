import { PLAYER_ERROR, PLAYER_POSITION, PLAYER_QUEUE, PLAYER_STATE } from "../constants/events";
import type { PlayContext } from "../types/generated/PlayContext";
import type { PlayerError } from "../types/generated/PlayerError";
import type { PlayerPosition } from "../types/generated/PlayerPosition";
import type { PlayerState } from "../types/generated/PlayerState";
import type { QueueSnapshot } from "../types/generated/QueueSnapshot";
import type { TrackId } from "../types/generated/TrackId";
import { TauriBridge } from "./TauriBridge";

/** Commands and events of the playback engine (spec 005). */
export class PlayerService {
  static playContext(context: PlayContext, start: TrackId): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("play_context", { context, start });
  }

  static togglePlay(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("toggle_play");
  }

  /** Plays or pauses the current track and makes `context` its list (its row was clicked). */
  static togglePlayInContext(context: PlayContext): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("toggle_play_in_context", { context });
  }

  static play(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("play");
  }

  static pause(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("pause");
  }

  static next(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("next");
  }

  static previous(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("previous");
  }

  static seek(positionMs: number): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("seek", { position_ms: positionMs });
  }

  static setVolume(volume: number): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("set_volume", { volume });
  }

  static toggleMute(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("toggle_mute");
  }

  static setShuffle(shuffle: boolean): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("set_shuffle", { shuffle });
  }

  static cycleRepeat(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("cycle_repeat");
  }

  static playNext(ids: TrackId[]): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("play_next", { ids });
  }

  static enqueue(ids: TrackId[]): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("enqueue", { ids });
  }

  static removeUpNext(index: number): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("remove_up_next", { index });
  }

  static moveUpNext(from: number, to: number): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("move_up_next", { from, to });
  }

  static clearUpNext(): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("clear_up_next");
  }

  static jumpTo(index: number): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("jump_to", { index });
  }

  static getPlayerState(): Promise<PlayerState> {
    return TauriBridge.invoke<PlayerState>("get_player_state");
  }

  static getQueue(): Promise<QueueSnapshot> {
    return TauriBridge.invoke<QueueSnapshot>("get_queue");
  }

  static onState(handler: (state: PlayerState) => void): Promise<() => void> {
    return TauriBridge.listen<PlayerState>(PLAYER_STATE, handler);
  }

  /** Sent about 4 times a second while playing. */
  static onPosition(handler: (position: PlayerPosition) => void): Promise<() => void> {
    return TauriBridge.listen<PlayerPosition>(PLAYER_POSITION, handler);
  }

  static onQueue(handler: (queue: QueueSnapshot) => void): Promise<() => void> {
    return TauriBridge.listen<QueueSnapshot>(PLAYER_QUEUE, handler);
  }

  static onError(handler: (error: PlayerError) => void): Promise<() => void> {
    return TauriBridge.listen<PlayerError>(PLAYER_ERROR, handler);
  }
}
