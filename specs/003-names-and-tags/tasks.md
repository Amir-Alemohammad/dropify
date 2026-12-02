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

- Needs tags count on the real folder (filled in by Task 8):
