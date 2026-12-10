export const TAG_EDITOR_LABELS = {
  heading: "Edit title and artist",
  rawFileName: "File name",
  title: "Title",
  artist: "Artist",
  guessed: "guessed",
  writeToFile: "Also save into the file",
  save: "Save",
  saving: "Saving…",
  cancel: "Cancel",
  reset: "Reset to file",
  nothingToWrite: "There is nothing to save into the file. Type a title or artist first.",
} as const;

/** Id that links the tag editor's Artist field to its list of suggestions. */
export const TAG_EDITOR_ARTIST_LIST_ID = "tag-editor-artists";

export const LOAD_ERROR_LABELS = {
  heading: "Dropify couldn't open your library",
  hint: "Your music files are untouched. Restart Dropify to try again; if it keeps happening, the log in ~/.local/state/dropify says more.",
} as const;

/** The scan button's two states, shared by the sidebar box, the narrow header and the folder chooser. */
export const SCAN_LABELS = {
  rescan: "Rescan",
  scanning: "Scanning…",
} as const;

/** Folder box head: whether the folder is being watched for new downloads (FR-004-8). */
export const WATCH_LABELS = {
  watching: "Watching folder",
  notWatching: "Not watching",
  retry: "Retry",
  retrying: "Retrying…",
} as const;

/** Toast texts for new downloads (FR-004-6). */
export const NEW_TRACKS_LABELS = {
  one: (name: string) => `New from Telegram: ${name}`,
  oneWithArtist: (title: string, artist: string) => `New from Telegram: ${title} — ${artist}`,
  oneNeedsName: (fileName: string) => `New from Telegram: ${fileName} · needs a name`,
  many: (count: number) => `${count} new tracks from Telegram`,
} as const;

export const CHOOSE_FOLDER_LABELS = {
  choose: "Choose folder",
  scanning: SCAN_LABELS.scanning,
} as const;

/** Ids that link each dialog to its heading. */
export const DIALOG_HEADING_IDS = {
  tagEditor: "tag-editor-heading",
  trackProperties: "track-properties-heading",
} as const;

export const PLAYER_LABELS = {
  bar: "Player",
  emptyTitle: "Nothing playing",
  emptyLine: "Nothing playing · Pick a track to start",
  showQueue: "Show queue",
  shuffle: "Shuffle",
  previous: "Previous",
  play: "Play",
  pause: "Pause",
  next: "Next",
  repeat: { Off: "Repeat: off", All: "Repeat: all", One: "Repeat: one" },
  like: "Like",
  allTracks: "All tracks",
  repeatOneMark: "1",
  seek: "Seek",
  seekOf: "of",
  volume: "Volume",
  mute: "Mute",
  unmute: "Unmute",
} as const;

export const QUEUE_LABELS = {
  drawer: "Play queue",
  title: "Queue",
  close: "Close queue",
  nowPlaying: "Now playing",
  nextUp: "Next up · added by you",
  then: "Then",
  thenFrom: "Then, from",
  shuffled: "(shuffled)",
  clear: "Clear",
  remove: "Remove from queue",
  nextUpEmpty: "Nothing added yet",
  thenEmpty: "Nothing left in this context",
  unknownTrack: "Unknown track",
  andMore: (count: number) => `and ${count} more`,
  moved: (from: number, to: number, total: number) =>
    `Moved from position ${from + 1} to ${to + 1} of ${total}`,
} as const;

/** The small label above a view's title, and the title itself; the Artist view's title is the artist's name. */
export const VIEW_LABELS = {
  all: { eyebrow: "Library", title: "All tracks" },
  recent: { eyebrow: "Library", title: "Recently added" },
  artists: { eyebrow: "Library", title: "Artists" },
  liked: { eyebrow: "Library", title: "Liked" },
  needsTags: { eyebrow: "Library", title: "Needs tags" },
  artist: { eyebrow: "Artist", title: "Artist" },
  playlist: { eyebrow: "Playlist", title: "Playlist" },
  settings: { eyebrow: "Dropify", title: "Settings" },
} as const;

export const VIEW_HEADER_LABELS = {
  search: "Search",
  searchPlaceholder: "Search tracks",
  sort: "Sort",
  play: "Play",
  shuffle: "Shuffle",
  rescan: SCAN_LABELS.rescan,
  trackCount: (count: number) => `${count} ${count === 1 ? "track" : "tracks"}`,
  artistCount: (count: number) => `${count} ${count === 1 ? "artist" : "artists"}`,
  withoutArtist: (count: number) =>
    `${count} ${count === 1 ? "track" : "tracks"} without an artist`,
} as const;

export const SORT_LABELS = {
  added: "Recently added",
  title: "Title A-Z",
  artist: "Artist A-Z",
  duration: "Longest first",
  playCount: "Most played",
  liked: "Recently liked",
  position: "Playlist order",
} as const;

export const TRACK_ROW_LABELS = {
  new: "New",
  needsTags: "Needs tags",
  error: "Can't play",
  unknownArtist: "Unknown artist",
  like: "Like",
  more: "More actions",
  arrivesWithPlaylists: "Arrives with playlists",
} as const;

export const TRACK_LIST_LABELS = {
  list: "Tracks",
  number: "#",
  title: "Title",
  artist: "Artist",
  added: "Added",
  duration: "Time",
} as const;

export const EMPTY_LABELS = {
  search: {
    title: (query: string) => `No tracks match “${query}”`,
    hint: "Search looks in titles, artists, albums and the original file names.",
  },
  all: {
    title: "No tracks yet",
    hint: "Music files in your folder appear here automatically.",
  },
  recent: {
    title: "No new files lately",
    hint: "New Telegram downloads appear here automatically.",
  },
  liked: {
    title: "No liked tracks yet",
    hint: "Tap the heart on any track to keep it here.",
  },
  needsTags: {
    title: "Every track has a name",
    hint: "New downloads with number-only names will show up here.",
  },
  artist: {
    title: "No tracks by this artist",
    hint: "Tracks appear here when their artist matches.",
  },
  playlist: {
    title: "This playlist is empty",
    hint: "Use a track's menu, Add to playlist, to put music here.",
  },
  artists: {
    title: "No artists yet",
    hint: "Artists appear here once your tracks have an artist name.",
  },
  searchArtists: {
    title: (query: string) => `No artists match “${query}”`,
    hint: "Try part of the artist's name.",
  },
} as const;

/** Shown as the label of a play context made from a search. */
export const SEARCH_CONTEXT_LABEL = (query: string) => `Search “${query}”`;

export const CONTEXT_MENU_LABELS = {
  menu: "Track actions",
  playNext: "Play next",
  addToQueue: "Add to queue",
  editTags: "Edit title & artist",
  like: "Like",
  unlike: "Unlike",
  addToPlaylist: "Add to playlist",
  showInFolder: "Show in folder",
  properties: "Properties",
  goToArtist: "Go to artist",
  removeFromPlaylist: "Remove from this playlist",
} as const;

/** The sidebar playlists, the name field, and the Add to playlist picker (FR-007-2 to FR-007-4). */
export const PLAYLIST_LABELS = {
  newPlaylist: "New playlist",
  newPlaylistItem: "New playlist…",
  nameLabel: "Playlist name",
  namePlaceholder: "Playlist name",
  create: "Create",
  cancel: "Cancel",
  none: "No playlists yet",
  pickerMenu: "Add to playlist",
  list: "Playlists",
  grip: "Drag to reorder",
  yes: "Yes",
  no: "No",
  rename: "Rename",
  delete: "Delete",
  save: "Save",
  removed: (count: number) => `Removed ${count} ${count === 1 ? "entry" : "entries"}`,
  removedSome: (done: number, total: number) =>
    `Removed ${done} of ${total} entries; the rest stay in the playlist`,
  confirmDelete: (name: string) => `Delete ${name}? Tracks stay in your library.`,
  trackMoved: (from: number, to: number, count: number) =>
    `Track moved from position ${from + 1} to ${to + 1} of ${count}`,
  alreadyIn: (playlist: string) => `Already in ${playlist}. Add again?`,
  added: (count: number, playlist: string, skipped: number) =>
    `Added ${count} to ${playlist}` + (skipped > 0 ? ` (${skipped} already there)` : ""),
  moved: (from: number, to: number, count: number) =>
    `Playlist moved from position ${from + 1} to ${to + 1} of ${count}`,
} as const;

export const TRACK_PROPERTIES_LABELS = {
  heading: "Properties",
  loading: "Loading…",
  close: "Close",
  path: "Path",
  size: "Size",
  bitrate: "Bitrate",
  format: "Format",
  fileName: "File name",
  tagTitle: "Title in the file",
  tagArtist: "Artist in the file",
  guessedTitle: "Title guessed from the file name",
  guessedArtist: "Artist guessed from the file name",
  overrideTitle: "Title you set",
  overrideArtist: "Artist you set",
  titleSource: "Title comes from",
  artistSource: "Artist comes from",
  missing: "—",
  unknown: "Unknown",
  bitrateValue: (kbps: number) => `${kbps} kbps`,
} as const;

export const NAME_SOURCE_LABELS = {
  Override: "Your edit",
  Tags: "The file's tags",
  Guess: "A guess from the file name",
  FileName: "The file name",
} as const;

export const AUDIO_FORMAT_LABELS = {
  Mp3: "MP3",
  M4a: "M4A",
  Flac: "FLAC",
  OggVorbis: "Ogg Vorbis",
  Wav: "WAV",
} as const;

export const SETTINGS_LABELS = {
  open: "Settings",
  heading: "Settings",
  sections: {
    folder: "Music folder",
    appearance: "Appearance",
    playback: "Playback",
    notifications: "Notifications",
    topBar: "Top bar",
    about: "About",
  },
  chooseFolder: "Choose folder…",
  scanning: SCAN_LABELS.scanning,
  theme: "Theme",
  themes: { System: "System", Light: "Light", Dark: "Dark" },
  keepPlaying: "Keep playing when the window is closed",
  inhibitSuspend: "Prevent sleep while playing",
  notifyNewDownloads: "New downloads from Telegram",
  notifyNowPlaying: "Now playing on track change",
  showTray: "Show tray icon",
  appName: (version: string) => `Dropify ${version}`,
  locations: { config: "Settings folder", data: "Library folder", cache: "Cache folder" },
  licensesHeading: "Open-source licenses",
  licenseSummary: "Dropify is MIT licensed.",
  fontsLicense:
    "Fonts: Bricolage Grotesque, Vazirmatn and JetBrains Mono, SIL Open Font License 1.1.",
  librariesNote: (count: number) =>
    `Uses ${count} open-source Rust and JavaScript libraries; see THIRD_PARTY_NOTICES.md.`,
  licensesFolder: "Installed copy of the licenses: /usr/share/doc/dropify/",
  saveFailed: (reason: string) => `Could not save the setting: ${reason}`,
} as const;
