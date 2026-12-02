# Open questions for the owner

Questions still open from specs 000 to 010. Answered ones are in `docs/owner-answers.md` and are applied to the specs. Where a proposal is given, saying nothing means the proposal is used.

## 000 Project setup

- App ID `app.dropify.Dropify`? (proposed)
- System title bar first, custom title bar later? (proposed)

## 001 Design system

- Draw a proper logo mark later instead of the letter D?

## 002 Library scan

- Scan subfolders 2 levels deep (proposed), or only the top folder?
- Keep missing tracks in the database for 90 days? (proposed)
- Support more than one folder later?

## 003 Names and tags

- Batch fixes such as "Swap title and artist" for several tracks? (proposed: later spec)
- Use Persian artist names in the known-artists list for guessing?

## 004 Folder watcher

- Add new downloads to the end of the current queue automatically? (proposed: no)
- "New" badge: until played, or 7 days, or both? (proposed: both)
- To check while planning: how Telegram Desktop names a file while it is downloading.

## 005 Playback engine

- Headphones unplugged: pause (proposed) or continue on speakers?
- True gapless playback in the first release? (proposed: no)
- Crossfade or volume normalization? (proposed: later spec)

## 006 Library views and search

- Show featured artists ("feat. X") under that artist too? (proposed: later)
- "Recently added" covers 30 days? (proposed)

## 007 Playlists and likes

- Allow the same track twice in a playlist after asking? (proposed: yes)
- Smart playlists? (proposed: later spec)

## 008 Now playing and queue

- Big "Now playing" screen? (proposed: later spec)
- Mini player? (proposed: later spec)

## 009 Desktop integration

- Now-playing notifications on track change? (proposed: off)
- Inhibit suspend while playing? (proposed: yes)

## 010 Packaging

- `.deb` and AppImage (proposed), Flatpak later?
- Check the name "Dropify" for existing apps and trademarks before any public release.
