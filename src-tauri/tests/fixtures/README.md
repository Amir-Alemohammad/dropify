# Audio fixtures

Small generated files in `audio/`, used by the Rust tests. All tones are 440 Hz sine waves.

| File | Purpose |
|---|---|
| `tone-cbr.mp3` | 3 s MP3, constant 128k |
| `tone-vbr.mp3` | 150 s MP3, VBR q9 mono 22 kHz, for seek tests (past 2:00) |
| `tone-vbr-noxing.mp3` | 5 s MP3, VBR q9 mono 22 kHz, no Xing header (seek without a seek table) |
| `tone.m4a` | 3 s AAC in M4A |
| `tone.flac` | 3 s FLAC |
| `tone.ogg` | 3 s OGG Vorbis |
| `tone.wav` | 3 s WAV (8 kHz mono to stay small) |
| `tone-opus.ogg` | 3 s OGG Opus, must be skipped by the scanner |
| `tagged.mp3` | ID3v2 title "Nightfall", artist "Sara Vahdat" |
| `junk-title.mp3` | title equal to its file stem, no artist |
| `cover.m4a` | embedded 64 px JPEG cover |
| `truncated.mp3` | first 10 KB of `tone-cbr.mp3` (corrupt file handling) |
| `named/1779036482_Kavian - Lantern.mp3` | untagged copy, for filename parser and scanner tests |

Regenerate with `scripts/make-fixtures.sh src-tauri/tests/fixtures/audio`.
The script skips files that already exist, so delete files first to regenerate them.
