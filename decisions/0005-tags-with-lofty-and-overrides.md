# ADR-0005: Read tags with lofty; keep edits as overrides, write to files only on request

## Status
Accepted (2026-12-02)

## Context
Telegram file names are often unusable (`3095571846.mp3`) or mix artist and title (`@NewTracks - Mahe Shab - Kaveh.mp3`). Tags inside the files are the best source when present. The owner needs a way to fix names. Writing into the files changes files that Telegram downloaded (P2), and a bad write could damage a file.

## Decision
- Read tags with the `lofty` crate (ID3v1, ID3v2 and MP4 atoms; also FLAC and Vorbis comments).
- An edit in the tag editor is first saved as an override in the library database. This is always safe and can be undone.
- The editor has an "Also save into the file" option, off by default (owner, 2026-12-02). When on, Dropify writes only the title and artist tags with `lofty`, keeps a backup copy of the original file until the write is verified, and never renames the file.

## Consequences
- The owner's fixes survive a rescan, and no file is touched unless asked.
- Fixes saved only as overrides are not seen by other players. The option above covers that.
- The display name order is override, then tags, then guessed name, then raw file name (glossary).
