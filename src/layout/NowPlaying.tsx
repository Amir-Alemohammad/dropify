import { BidiText } from "../components/BidiText";
import { Cover } from "../components/Cover";
import { IconButton } from "../components/IconButton";
import { PLAYER_LABELS } from "../constants/labels";
import { useLibraryStore } from "../state/useLibraryStore";
import { usePlayerStore } from "../state/usePlayerStore";

/** Cover, title, artist and the like heart; the empty hint when no library track is loaded. */
export function NowPlaying() {
  const current = usePlayerStore((state) => state.player.current);
  const track = useLibraryStore((state) =>
    current === null ? undefined : state.tracksById[current],
  );

  if (!track) {
    return (
      <div className="np np--empty">
        <p className="np__title t-secondary">{PLAYER_LABELS.emptyTitle}</p>
        <p className="np__artist t-secondary">{PLAYER_LABELS.emptyHint}</p>
      </div>
    );
  }

  const title = track.title ?? track.file_name;
  const artist = track.artist ?? "";
  return (
    <div className="np">
      <Cover coverPath={track.cover_path ?? undefined} label={artist || title} size="lg" />
      <div className="np__text">
        <BidiText as="p" className="np__title" text={title} tooltip={title} />
        {artist && <BidiText as="p" className="np__artist" text={artist} tooltip={artist} />}
      </div>
      {/* Likes arrive with playlists (R69). */}
      <IconButton
        icon="heart"
        label={PLAYER_LABELS.like}
        aria-disabled="true"
        title={PLAYER_LABELS.likeSoon}
      />
    </div>
  );
}
