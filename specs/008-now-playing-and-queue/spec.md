# Spec 008: Now playing bar and queue

## Summary

This spec defines the player bar along the bottom of the window and the queue drawer, as in the prototype (P8). Both display the playback state owned by the core (spec 005, P5) and send its commands.

## Release

First release.

## Users and scenarios

- **Glance and control:** the owner sees what plays, likes it, skips it, or drags the seek bar.
- **Check what's next:** the owner opens the queue, sees up next and the rest of the context, removes one, and reorders two.

## Functional requirements

- FR-008-1: The player bar has three parts:
  - Left: cover, title and artist (both `dir="auto"`, cut with an ellipsis when long, full text in a tooltip), and the like heart. Clicking the title opens the view the track was played from and scrolls to it; clicking the artist opens the artist.
  - Middle: shuffle, previous, play/pause (a round button), next, repeat (shows "1" for Repeat One), and under them the seek bar with the position and duration in tabular figures.
  - Right: the queue button (accent color when the drawer is open), a volume icon (click to mute) and a volume slider.
- FR-008-2: With nothing loaded, the left part says "Nothing playing · Pick a track to start", and Play starts All tracks from the top.
- FR-008-3: Dragging the seek bar shows the target time while dragging, and seeks once on release. Clicking on the bar seeks there. The bar follows `player:position` events and never jumps back while the owner drags.
- FR-008-4: Scrolling the mouse wheel over the volume slider changes volume by 5. Keyboard: Ctrl+Right and Ctrl+Left for next and previous, Ctrl+Up and Ctrl+Down for volume, Left and Right arrows on the focused seek bar seek by 5 seconds.
- FR-008-5: The queue drawer opens from the queue button. It shows three sections: Now playing; Next up · added by you (up next, in order); Then, from <context name> (the rest of the context, with "(shuffled)" when shuffle is on). At least 50 upcoming context tracks are shown, then "and N more".
- FR-008-6: In the queue, clicking a track jumps to it. Up next items can be removed (×) and reordered by drag and drop. "Clear" empties up next.
- FR-008-7: The drawer is beside the list on wide windows and overlays it at 1100 px and narrower (spec 001). Its open or closed state is remembered.
- FR-008-8: The window title shows "<title> — <artist> · Dropify" while playing and "Dropify" otherwise.

## Acceptance criteria

- AC-008-1: Playing a track shows its cover, title and artist in the bar, and the window title changes.
- AC-008-2: Dragging the seek bar to the middle and releasing jumps there once; the position keeps counting from there.
- AC-008-3: Each button in the middle part works as in spec 005 (AC-005-1 to AC-005-5), and shuffle and repeat show their state in the accent color.
- AC-008-4: Adding 2 tracks with "Add to queue" shows them under "Next up · added by you"; removing one and dragging the other above it changes the play order.
- AC-008-5: Clicking a track in "Then, from …" plays it and the queue updates.
- AC-008-6: The keyboard shortcuts in FR-008-4 work when focus is not in a text field.

## Open questions

- Should there be a larger "Now playing" screen with a big cover (for example on double-click of the cover)? (proposed: later spec)
- Show a mini player mode (a small always-on-top window)? (proposed: later spec)
