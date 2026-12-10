# Telegram Desktop download naming (spec 004, Task 1)

Observed on 2026-12-10 with `inotifywait -m -e create,modify,moved_to,moved_from,close_write,delete` on `~/Downloads/Telegram Desktop`, read-only, while the owner downloaded one song (7.9 MB MP3, about 12 seconds).

## Result

- Telegram Desktop writes straight into the final file name. There is no temporary name, no extra extension and no rename (`moved_to`) at the end.
- Event sequence: one `CREATE`, then about 5 `MODIFY` events per second for the whole download (never more than 1 second apart), then `CLOSE_WRITE`. In the same second Telegram opened the file again: two more `MODIFY` events and a second `CLOSE_WRITE`.
- So `IGNORED_TEMP_PATTERNS` is empty, and the name alone cannot tell a finished download from a running one.

## Consequences for the watcher

- The settle rule of FR-004-2 (size unchanged for 3 seconds, then a decoder probe) is what keeps a partial download out of the library. FR-004-3 already says so; the spec needs no change.
- The first `CLOSE_WRITE` is not the end: the file was written again right after it. The watcher must not list a file on `CLOSE_WRITE` alone.
- A download that stalls on the network for more than 3 seconds leaves a partial file whose size is stable and whose first part decodes. To keep it out, a file the watcher has seen being written is only settled once a `CLOSE_WRITE` has arrived after its last `MODIFY` (the file is no longer open for writing). Files found by the polling fallback or the start-up scan have no events and use the size rule alone.
