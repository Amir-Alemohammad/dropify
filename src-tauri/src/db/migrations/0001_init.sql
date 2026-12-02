CREATE TABLE schema_migrations (
    version    INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

CREATE TABLE tracks (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    rel_path         TEXT    NOT NULL UNIQUE,
    size             INTEGER NOT NULL,
    file_modified_at INTEGER NOT NULL,
    fingerprint      TEXT    NOT NULL,
    format           TEXT    NOT NULL,
    duration_ms      INTEGER NOT NULL,
    bitrate          INTEGER,
    tag_title        TEXT,
    tag_artist       TEXT,
    tag_album        TEXT,
    has_cover        INTEGER NOT NULL DEFAULT 0,
    guessed_title    TEXT,
    guessed_artist   TEXT,
    first_seen_at    INTEGER NOT NULL,
    missing_since    INTEGER
);

CREATE INDEX idx_tracks_fingerprint ON tracks (fingerprint);

CREATE TABLE overrides (
    track_id           INTEGER PRIMARY KEY REFERENCES tracks (id) ON DELETE CASCADE,
    title              TEXT,
    artist             TEXT,
    written_to_file_at INTEGER
);

CREATE TABLE scans (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at  INTEGER NOT NULL,
    finished_at INTEGER,
    added       INTEGER NOT NULL DEFAULT 0,
    updated     INTEGER NOT NULL DEFAULT 0,
    missing     INTEGER NOT NULL DEFAULT 0,
    restored    INTEGER NOT NULL DEFAULT 0,
    total       INTEGER NOT NULL DEFAULT 0
);
