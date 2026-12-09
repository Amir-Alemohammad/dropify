CREATE TABLE plays (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    track_id  INTEGER NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    played_at INTEGER NOT NULL,
    completed INTEGER NOT NULL
);

CREATE INDEX idx_plays_track ON plays (track_id);

ALTER TABLE tracks ADD COLUMN last_error TEXT;
