//! Local database (section 7).
//!
//! Implements the schema for vehicle records, modification records and
//! installation records, designed so a central database can sync against
//! it later (not built in Phase 1). No UI currently reads or writes real
//! rows here beyond what's needed for the schema itself to be exercised
//! by tests — see docs/PROJECT_STATUS.md.

use rusqlite::Connection;

pub const SCHEMA_SQL: &str = include_str!("schema.sql");

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

pub fn open_and_migrate(path: &std::path::Path) -> Result<Connection, DbError> {
    let conn = Connection::open(path)?;
    conn.execute_batch(SCHEMA_SQL)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_applies_cleanly_to_in_memory_db() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA_SQL).unwrap();

        let table_count: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(
            table_count >= 3,
            "expected at least the 3 core tables from section 7"
        );
    }
}
