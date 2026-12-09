mod common;

use common::TempHome;
use dropify_lib::constants::db::MIGRATIONS;
use dropify_lib::db::{Database, Migrator};
use dropify_lib::errors::AppError;
use rusqlite::Connection;

const TABLES: [&str; 9] = [
    "tracks",
    "overrides",
    "scans",
    "schema_migrations",
    "plays",
    "player_state",
    "playlists",
    "playlist_items",
    "likes",
];

fn latest() -> u32 {
    MIGRATIONS.last().expect("migrations").0
}

fn version(conn: &Connection) -> u32 {
    conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |r| r.get(0),
    )
    .expect("read version")
}

fn table_count(conn: &Connection, name: &str) -> u32 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [name],
        |r| r.get(0),
    )
    .expect("count tables")
}

#[test]
fn fresh_database_gets_the_latest_version_and_every_table() {
    let db = Database::open_in_memory().expect("open");
    db.with_conn(|conn| {
        assert_eq!(version(conn), latest());
        for table in TABLES {
            assert_eq!(table_count(conn, table), 1, "table {table}");
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn running_twice_applies_nothing_new() {
    let mut conn = Connection::open_in_memory().unwrap();
    assert_eq!(
        Migrator::run(&mut conn, MIGRATIONS).unwrap(),
        MIGRATIONS.len()
    );
    assert_eq!(Migrator::run(&mut conn, MIGRATIONS).unwrap(), 0);
    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows as usize, MIGRATIONS.len());
}

#[test]
fn broken_migration_rolls_back_and_keeps_version_one() {
    let mut conn = Connection::open_in_memory().unwrap();
    Migrator::run(&mut conn, &MIGRATIONS[..1]).unwrap();
    let broken = [
        MIGRATIONS[0],
        (
            2,
            "CREATE TABLE half_done (id INTEGER); INSERT INTO missing_table VALUES (1);",
        ),
    ];
    let result = Migrator::run(&mut conn, &broken);
    assert!(matches!(result, Err(AppError::Database(_))), "{result:?}");
    assert_eq!(version(&conn), 1);
    assert_eq!(
        table_count(&conn, "half_done"),
        0,
        "partial work rolled back"
    );
}

#[test]
fn open_sets_wal_and_foreign_keys_and_persists_on_disk() {
    let home = TempHome::new();
    let path = home.path().join("library.db");
    let db = Database::open(&path).expect("open file");
    db.with_conn(|conn| {
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
        assert_eq!(fk, 1);
        Ok(())
    })
    .unwrap();
    drop(db);
    let reopened = Database::open(&path).expect("reopen");
    reopened
        .with_conn(|conn| {
            assert_eq!(version(conn), latest());
            Ok(())
        })
        .unwrap();
}

#[test]
fn deleting_a_track_cascades_to_its_override_and_rel_path_is_unique() {
    let db = Database::open_in_memory().unwrap();
    db.with_tx(|tx| {
        let insert = "INSERT INTO tracks (rel_path, size, file_modified_at, fingerprint, format, duration_ms, first_seen_at) VALUES (?1, 1, 1, 'f', 'mp3', 1, 1)";
        tx.execute(insert, ["a.mp3"])?;
        tx.execute("INSERT INTO overrides (track_id, title) VALUES (1, 'T')", [])?;
        assert!(tx.execute(insert, ["a.mp3"]).is_err(), "rel_path unique");
        tx.execute("DELETE FROM tracks WHERE id = 1", [])?;
        let left: u32 = tx.query_row("SELECT COUNT(*) FROM overrides", [], |r| r.get(0))?;
        assert_eq!(left, 0);
        Ok(())
    })
    .unwrap();
}

#[test]
fn with_tx_rolls_back_when_the_closure_fails() {
    let db = Database::open_in_memory().unwrap();
    let result: Result<(), AppError> = db.with_tx(|tx| {
        tx.execute("INSERT INTO scans (started_at) VALUES (1)", [])?;
        Err(AppError::Internal("stop".into()))
    });
    assert!(result.is_err());
    let rows: u32 = db
        .with_conn(|conn| Ok(conn.query_row("SELECT COUNT(*) FROM scans", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(rows, 0);
}

#[test]
fn plays_go_with_their_track_and_tracks_keep_a_last_error() {
    let db = Database::open_in_memory().unwrap();
    db.with_tx(|tx| {
        tx.execute(
            "INSERT INTO tracks (rel_path, size, file_modified_at, fingerprint, format, \
             duration_ms, first_seen_at, last_error) VALUES ('a.mp3', 1, 1, 'f', 'mp3', 1, 1, 'bad')",
            [],
        )?;
        tx.execute(
            "INSERT INTO plays (track_id, played_at, completed) VALUES (1, 5, 1)",
            [],
        )?;
        tx.execute("DELETE FROM tracks WHERE id = 1", [])?;
        let left: u32 = tx.query_row("SELECT COUNT(*) FROM plays", [], |r| r.get(0))?;
        assert_eq!(left, 0);
        Ok(())
    })
    .unwrap();
}
