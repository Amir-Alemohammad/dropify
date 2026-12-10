# Spec 003 Track Names and Tags: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

Build order with spec 002: spec 002 Tasks 1-5, then Tasks 1-4 here, then spec 002 Tasks 6-8, then Tasks 5-8 here.

## Build

- [ ] [assistant] Task 1: TextNormalizer, KnownArtists and NameParser (AC-003-1)
- [ ] [assistant] Task 2: JunkTagFilter (AC-003-3)
- [ ] [assistant] Task 3: TagReader (AC-003-2, AC-003-3)
- [ ] [assistant] Task 4: CoverCache (AC-003-8)
- [ ] [assistant] Task 5: Overrides, track details and the tag-edit commands (AC-003-4, AC-003-7)
- [ ] [assistant] Task 6: TagWriter with backup and verification (AC-003-5, AC-003-6)
- [ ] [assistant] Task 7: Tag editor dialog and needs-tags indicators (AC-003-4)
- [ ] [assistant] Task 8: In-app checks on fixture copies, real folder read-only (AC-003-4 to AC-003-8)

## Review

- [ ] [owner] Look through your real library: are the cleaned-up names right? Note any file whose guess is wrong so a parser rule can be added
- [ ] [owner] Fix one "Needs tags" song in the editor and check it stays fixed after restarting (AC-003-4)
- [ ] [owner] Decide whether Persian artist names should help guessing (spec 003 open question)

## Notes

- Needs tags count on the real folder (Task 8 Step 5, read-only first scan of `~/Downloads/Telegram Desktop`, isolated XDG dirs, 68 tracks): 2 need tags (3%). `20481_1760224581337.mp3` has no title or artist (title from the file name); `hazy_in_shadow.mp3` has a guessed title but no artist.
- Title sources: Tags 45, Guess 22, FileName 1. Artist sources: Tags 65, Guess 1, missing 2. No overrides.
- Lofty bad-frame drop (R41, "tags unreadable" debug line): 0 files. Only lofty's own "Using bitrate to estimate duration" warnings (4) and "Frame header uses a reserved layer" debug lines appeared; they do not drop tags. Debug logging needed a temporary, reverted `with_max_level(DEBUG)` in the logger, because the logger ignores `RUST_LOG`.
- Task 8 Steps 1-4 (GUI edits in the tag dialog) are deferred to spec 006 per R51; see its plan, "Carry-forward from spec 003".
