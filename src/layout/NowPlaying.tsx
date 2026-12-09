import { Cover } from "../components/Cover";
import { IconButton } from "../components/IconButton";
import { PLAYER_LABELS } from "../constants/labels";
import { PlayingSourceNavigator } from "../services/library/PlayingSourceNavigator";
import { useLibraryStore } from "../state/useLibraryStore";
import { usePlayerStore } from "../state/usePlayerStore";
import { NowPlayingLink } from "./NowPlayingLink";

/** Cover, title, artist and the like heart; the empty hint when no library track is loaded. */
export function NowPlaying() {
  const current = usePlayerStore((state) => state.player.current);
  const source = usePlayerStore((state) => state.source);
  const track = useLibraryStore((state) =>
    current === null ? undefined : state.tracksById[current],
  );

  if (!track) {
    return (
      <div className="np np--empty">
        <p className="t-secondary">{PLAYER_LABELS.emptyLine}</p>
      </div>
    );
  }

  const title = track.title ?? track.file_name;
  const artist = track.artist ?? "";
  return (
    <div className="np">
      <Cover coverPath={track.cover_path ?? undefined} label={artist || title} size="lg" />
      <div className="np__text">
        <NowPlayingLink
          className="np__title"
          text={title}
          onOpen={() => PlayingSourceNavigator.openSource(source, track.id)}
        />
        {artist && (
          <NowPlayingLink
            className="np__artist"
            text={artist}
            onOpen={() => PlayingSourceNavigator.openArtist(track)}
          />
        )}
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
