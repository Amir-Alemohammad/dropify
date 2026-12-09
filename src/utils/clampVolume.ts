import { VOLUME_MAX, VOLUME_MIN } from "../constants/shortcuts";

export function clampVolume(volume: number): number {
  return Math.min(VOLUME_MAX, Math.max(VOLUME_MIN, volume));
}
