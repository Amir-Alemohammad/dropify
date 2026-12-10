import { PLAYLIST_LABELS } from "../constants/labels";
import { PlaylistService } from "../services/PlaylistService";
import type { NewPlaylistInputProps } from "../types/playlist";
import { PlaylistNameField } from "./PlaylistNameField";

/** An inline field that creates a playlist: Enter or Create makes it, Esc cancels, the core's refusal shows below. */
export function NewPlaylistInput({ onCreated, onCancel }: NewPlaylistInputProps) {
  return (
    <PlaylistNameField
      submitLabel={PLAYLIST_LABELS.create}
      onSubmit={async (name) => onCreated(await PlaylistService.create(name))}
      onCancel={onCancel}
    />
  );
}
