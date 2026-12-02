# ADR-0001: Local folder only, no Telegram connection

## Status
Accepted (2026-12-02)

## Context
The owner downloads music from Telegram with Telegram Desktop, which saves files into `~/Downloads/Telegram Desktop`. On 2026-12-02 that folder held 68 audio files (56 `.mp3`, 12 `.m4a`). Three options were considered:
1. Play the local folder only.
2. Play the local folder and also log in to Telegram (MTProto API) to browse and stream music from chats and channels.
3. Use the Telegram account only.

Options 2 and 3 need a Telegram API ID, a login flow, session storage, sync logic and handling of Telegram rate limits. They also put the owner's Telegram account in the app.

## Decision
The owner chose option 1 on 2026-12-02. Dropify reads music only from a local folder, by default `~/Downloads/Telegram Desktop`, and watches it for new downloads (spec 004). It never connects to Telegram (P1).

## Consequences
- No login, no API keys and no account data, so the app stays simple and private (P3).
- Music only appears after the owner downloads it in Telegram Desktop.
- Telegram's file names are often messy or just numbers, so name cleanup and tag editing (spec 003) are core features.
- A later spec (100+) could add more folders. A Telegram connection would need a new ADR that supersedes this one.
