//! Library database file name and the embedded, numbered schema migrations.

pub const DB_FILE_NAME: &str = "library.db";

/// Every migration in order, embedded in the binary (FR-002-12). Later specs append here.
pub const MIGRATIONS: &[(u32, &str)] = &[
    (1, include_str!("../db/migrations/0001_init.sql")),
    (2, include_str!("../db/migrations/0002_plays.sql")),
    (3, include_str!("../db/migrations/0003_player_state.sql")),
    (4, include_str!("../db/migrations/0004_playlists_likes.sql")),
];
