use rusqlite::Connection;

use crate::errors::AppError;

/// Applies numbered migrations, each in its own transaction, and records them in `schema_migrations`.
#[derive(Debug)]
pub struct Migrator;

impl Migrator {
    /// Applies every migration newer than the recorded version, in order.
    /// Returns how many were applied. A failing migration is rolled back, the previous
    /// version stays recorded, and nothing after it runs.
    pub fn run(conn: &mut Connection, migrations: &[(u32, &str)]) -> Result<usize, AppError> {
        let current = Self::current_version(conn)?;
        let mut applied = 0;
        for (version, sql) in migrations.iter().filter(|(version, _)| *version > current) {
            Self::apply(conn, *version, sql)?;
            applied += 1;
        }
        Ok(applied)
    }

    fn current_version(conn: &Connection) -> Result<u32, AppError> {
        let has_table: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_migrations')",
            [],
            |row| row.get(0),
        )?;
        if !has_table {
            return Ok(0);
        }
        Ok(conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?)
    }

    fn apply(conn: &mut Connection, version: u32, sql: &str) -> Result<(), AppError> {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, strftime('%s', 'now'))",
            [version],
        )?;
        tx.commit()?;
        Ok(())
    }
}
