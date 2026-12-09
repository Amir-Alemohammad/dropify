CREATE TABLE playlists (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT    NOT NULL,
    created_at INTEGER NOT NULL,
    position   INTEGER NOT NULL
);

CREATE TABLE playlist_items (
    playlist_id INTEGER NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    track_id    INTEGER NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    PRIMARY KEY (playlist_id, position)
);

CREATE INDEX idx_playlist_items_track ON playlist_items (track_id);

CREATE TABLE likes (
    track_id INTEGER PRIMARY KEY REFERENCES tracks (id) ON DELETE CASCADE,
    liked_at INTEGER NOT NULL
);

-- Keeps positions dense when a row goes, including through the cascade that deletes the
-- items of a purged track. Rows after the gap pass through negative positions so the
-- (playlist_id, position) key never collides. Skipped while the playlist itself is being
-- deleted (its row is already gone then).
CREATE TRIGGER playlist_items_close_gap AFTER DELETE ON playlist_items
WHEN EXISTS (SELECT 1 FROM playlists WHERE id = OLD.playlist_id)
BEGIN
    UPDATE playlist_items SET position = -position
    WHERE playlist_id = OLD.playlist_id AND position > OLD.position;
    UPDATE playlist_items SET position = -position - 1
    WHERE playlist_id = OLD.playlist_id AND position < 0;
END;
