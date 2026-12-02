# Owner answers

Answers the owner gave to the open questions, and where each one was applied.

## 2026-12-02

| Question | Answer | Applied in |
|---|---|---|
| Where are title and artist fixes saved? | In Dropify's database; "Also save into the file" is an option, off by default. | ADR-0005 (now Accepted), spec 003 |
| Which formats in the first release? | MP3, M4A, FLAC, OGG (Vorbis) and WAV. Opus later. | spec 002 FR-002-3, spec 005 AC-005-7, spec 010 FR-010-2, glossary |
| Closing the window while music plays? | Keep playing in the background. | spec 009 FR-009-3 |
| Interface language? | English first; Persian interface later. Persian track names fully supported. | spec 006 FR-006-18, later ideas 100 |
| Where does the code live? | Private GitHub repository on the owner's account. | spec 010 FR-010-12 |
| Start-up behaviour? | Restore the last track paused; never autoplay. | spec 005 FR-005-16 |
| New-download notifications? | Yes, on by default. | spec 004 FR-004-7, spec 009 FR-009-8 |
| Tray icon? | Yes, on by default. | spec 009 FR-009-7, AC-009-6 |
| Start at login? | Not in the first release. | spec 009 FR-009-11, later ideas 113 |
| Playlist export (`.m3u8`)? | Not in the first release. | spec 007 FR-007-9, later ideas 114 |
| Accent color? | Keep saffron. | spec 001 FR-001-1 |
| Memory targets (P4)? | Measure PSS, then set realistic targets: under 300 MB window open, under 80 MB hidden (empty app measured at about 177 MB PSS open, 59 MB core). | constitution P4, specs 005, 009, 010, release checklist |
