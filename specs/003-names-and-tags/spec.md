# Spec 003: Track names and tags

## Summary

Telegram file names are often messy. This spec defines where a track's title, artist, cover and duration come from: the file's own tags first (read with `lofty`, ADR-0005), then a name parser that cleans up the raw file name, and finally the owner's own edits in the tag editor. It also defines the "Needs tags" list (P7).

## Release

First release.

## Users and scenarios

- **Tagged file:** `Sara Vahdat - Nightfall.mp3` has ID3 tags; Dropify shows the tag title and artist, and the embedded cover.
- **Messy name, no tags:** `1779036482_Kavian - Lantern.mp3` shows as "Lantern" by "Kavian", marked as a guess.
- **Number-only name:** `3095571846.mp3` has no tags and no usable name; it shows under "Needs tags" with its raw name.
- **Wrong guess:** `@NewTracks - Mahe Shab - Kaveh.mp3` guesses the artist as "Mahe Shab"; the owner swaps the fields in the editor and the fix stays after every rescan.

## Functional requirements

- FR-003-1: The tag reader (`TagReader`) reads title, artist, album, album artist, track number, year, embedded cover, duration and bitrate from ID3v1, ID3v2 (2.3 and 2.4) and MP4 tags. Text in other encodings is decoded with `lofty`'s handling, and empty or whitespace-only values count as missing.
- FR-003-2: Tag values that are clearly junk count as missing (proposed list): a title equal to the file name without extension, a title that is only digits, an artist or title that is a URL or a Telegram handle (`@name`), and "Unknown", "Track 1" and similar defaults.
- FR-003-3: The name parser (`NameParser`) cleans the raw file name in this order, as tested on the owner's 68 files in the prototype:
  1. Remove the extension.
  2. Cut everything from a full-width or plain vertical bar (`｜`, `|`) onward (YouTube-style suffixes and Persian repeats).
  3. Cut `_Official_Video…`, ` I Official Audio`, `(320)` and similar quality or video markers.
  4. Remove bracketed IDs: `[r3_cPUHGnYE]`, `[2036803112]`.
  5. Remove a leading Telegram message ID with underscore (`1779036482_`), a leading track number (`01. `), and a leading channel handle (`@NewTracks - `).
  6. Remove a trailing `-` followed by 6 or more digits (`Shabe Barooni-1473829015`).
  7. Replace `_-_` with ` - ` and `_` with a space; collapse spaces; trim trailing ` -`.
  8. If nothing but digits remains, there is no guess.
- FR-003-4: The parser then splits artist and title:
  - On ` - `: the first part is the artist, the rest the title; a repeated artist (`Darya - Darya - Sepideh`) is removed.
  - Without ` - `: if the name starts with a known artist (an artist already in the library from tags or overrides), that part is the artist.
  - Otherwise the whole name is the title and the artist is unknown.
  - A title left as only `ft`, `ft.`, `feat` or `feat.` counts as missing.
- FR-003-5: The display name order is override, then tags, then guessed name, then raw file name (ADR-0005). The UI marks a guessed field with a small "guessed" hint in the tag editor and in the track's tooltip (P7).
- FR-003-6: A track "needs tags" when its display title or display artist is missing. The "Needs tags" view (spec 006) lists them, and the sidebar shows their count in the warning color.
- FR-003-7: The tag editor opens from a track's ⋯ menu ("Edit title & artist") and shows: the raw file name (read-only), Title, Artist (with suggestions from existing artists), and the "Also save into the file" checkbox (ADR-0005). Save and Cancel; Esc cancels.
- FR-003-8: Saving stores an override in the database at once and updates every view, the queue and the player bar.
- FR-003-9: When "Also save into the file" is checked, the core:
  1. copies the file to `~/.cache/dropify/tag-backup/` (P2);
  2. writes only the title and artist tags with `lofty`, keeping all other tags and the audio data unchanged;
  3. re-reads the file and checks it still decodes and the tags match;
  4. deletes the backup on success, or restores the backup and shows an error on failure.
  The file is never renamed.
- FR-003-10: "Reset to file" in the editor removes the override, so the name falls back to tags or the guess.
- FR-003-11: Embedded covers are extracted once to `~/.cache/dropify/covers/<fingerprint>.jpg`, scaled to 256 px (proposed), and served to the UI as local files. Without a cover, the initials gradient is used (spec 001).
- FR-003-12: The duration comes from the decoder's stream info when tags do not have it. The prototype's size-based estimate is never used in the real app.

## Content and data

### Name parser examples (from the owner's folder)

| Raw file name | Guessed artist | Guessed title |
|---|---|---|
| `1779036482_Kavian - Lantern.mp3` | Kavian | Lantern |
| `Rad_Namdar_-_Mah [Qw8rT5nBc2e].mp3` | Rad Namdar | Mah |
| `01. Old Harbor, Kavian - SIREN11 (feat. Kavian).m4a` | Old Harbor, Kavian | SIREN11 (feat. Kavian) |
| `1671830492_Darya - Darya - Sepideh (feat. Nima Roo).mp3` | Darya | Sepideh (feat. Nima Roo) |
| `Rad_Namdar_Gole_Sorkh_｜_OFFICIAL_TRACK_….m4a` | Rad Namdar (known artist) | Gole Sorkh |
| `Darya - Parvaz I Official Audio [mXk3J9aL-d7].m4a` | Darya | Parvaz |
| `Shabe Barooni-1473829015.mp3` | — | Shabe Barooni |
| `3095571846.mp3` | — | — (needs tags) |

These cases become the parser's unit tests (one test file, P10).

## Acceptance criteria

- AC-003-1: Every row of the examples table passes as a unit test of `NameParser`.
- AC-003-2: A test MP3 with ID3 title "Nightfall" and artist "Sara Vahdat" shows those values even though its file name says something else.
- AC-003-3: A test file whose ID3 title equals its file name and has no artist shows the parser's guess instead (FR-003-2).
- AC-003-4: Editing a "Needs tags" track's title and artist removes it from "Needs tags", updates the row, the queue and the player bar at once, and the change survives an app restart and a rescan.
- AC-003-5: Saving with "Also save into the file" on a test copy changes only its title and artist tags (checked by reading the file with another tool, for example `ffprobe`), the file still plays, its name and size of audio data are unchanged, and no backup is left behind.
- AC-003-6: With the test file made read-only, saving into the file shows "Couldn't save into the file: it is read-only. Your change is saved in Dropify." and keeps the override.
- AC-003-7: "Reset to file" restores the tag or guessed name.
- AC-003-8: A test M4A with embedded cover art shows the cover in the list and player bar.

## Open questions

- Should Dropify offer a batch fix, such as "Swap title and artist" for several selected tracks? (proposed for a later spec)
- Should the parser also guess from Persian file names, for example a Persian artist name in the known-artists list?
