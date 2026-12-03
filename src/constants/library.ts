import type { AudioFormat } from "../types/generated/AudioFormat";

export const FORMAT_LABELS: Record<AudioFormat, string> = {
  Mp3: "MP3",
  M4a: "M4A",
  Flac: "FLAC",
  OggVorbis: "OGG",
  Wav: "WAV",
};

export const NO_NEW_FILES_MESSAGE = "No new files";
export const NEVER_SCANNED_LABEL = "Not scanned yet";
export const PICKER_TITLE = "Choose your music folder";
export const TOAST_DURATION_MS = 4000;
