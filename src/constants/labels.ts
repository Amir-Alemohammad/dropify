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
  nothingToWrite: "There is nothing to save into the file. Change the title or artist first.",
} as const;

/** Id that links the tag editor's Artist field to its list of suggestions. */
export const TAG_EDITOR_ARTIST_LIST_ID = "tag-editor-artists";

export const LOAD_ERROR_LABELS = {
  heading: "Dropify couldn't open your library",
  hint: "Your music files are untouched. Restart Dropify to try again; if it keeps happening, the log in ~/.local/state/dropify says more.",
} as const;

export const CHOOSE_FOLDER_LABELS = {
  choose: "Choose folder",
  scanning: "Scanning…",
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
  likeSoon: "Likes arrive with playlists",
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
