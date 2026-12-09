-- The last playback session, one row, restored paused on the next start (FR-005-16).
CREATE TABLE player_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    current_track_id INTEGER,
    position_ms INTEGER NOT NULL,
    context_json TEXT NOT NULL,
    up_next_json TEXT NOT NULL,
    order_json TEXT NOT NULL,
    order_cursor INTEGER,
    shuffle INTEGER NOT NULL,
    repeat TEXT NOT NULL,
    volume INTEGER NOT NULL,
    muted INTEGER NOT NULL,
    saved_at INTEGER NOT NULL
);
