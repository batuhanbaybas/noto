//! SQLite connection setup and schema migrations.
//!
//! This module only owns the connection and the schema. Feature repositories
//! build on top of [`Database`] and are the only place SQL queries may live.

mod migrations;

use std::fmt;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

const DATABASE_FILE_NAME: &str = "noto.db";

#[derive(Debug)]
pub enum DbError {
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
    /// The database was written by a newer app version.
    UnsupportedSchemaVersion {
        found: u32,
        supported: u32,
    },
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "database I/O error: {err}"),
            Self::Sqlite(err) => write!(f, "SQLite error: {err}"),
            Self::UnsupportedSchemaVersion { found, supported } => write!(
                f,
                "database schema version {found} is newer than the supported version {supported}"
            ),
        }
    }
}

impl std::error::Error for DbError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Sqlite(err) => Some(err),
            Self::UnsupportedSchemaVersion { .. } => None,
        }
    }
}

impl From<std::io::Error> for DbError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<rusqlite::Error> for DbError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Sqlite(err)
    }
}

/// Shared database handle stored in Tauri managed state.
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Opens (or creates) the database inside `data_dir` and migrates it to the
    /// latest schema.
    pub fn open_in_dir(data_dir: &Path) -> Result<Self, DbError> {
        std::fs::create_dir_all(data_dir)?;
        let conn = Connection::open(data_dir.join(DATABASE_FILE_NAME))?;
        // WAL is persistent in the file; it lets reads proceed during writes
        // and makes commits cheaper, which suits frequent autosaves.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        // FULL fsyncs the WAL on every commit so a committed note survives a
        // power loss or OS crash, not only an app crash.
        conn.pragma_update(None, "synchronous", "FULL")?;
        Self::from_connection(conn)
    }

    fn from_connection(mut conn: Connection) -> Result<Self, DbError> {
        // Foreign key enforcement is per-connection and off by default.
        conn.pragma_update(None, "foreign_keys", true)?;
        migrations::run(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Access to the underlying connection for repositories.
    pub fn connection(&self) -> &Mutex<Connection> {
        &self.conn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_test_db() -> Database {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        Database::from_connection(conn).expect("migrate")
    }

    fn insert_note(conn: &Connection, id: &str, color: &str) -> rusqlite::Result<usize> {
        conn.execute(
            "INSERT INTO notes (id, color, created_at, updated_at) VALUES (?1, ?2, 0, 0)",
            (id, color),
        )
    }

    fn insert_window(conn: &Connection, note_id: &str, x: f64) -> rusqlite::Result<usize> {
        conn.execute(
            "INSERT INTO note_windows (note_id, x_ratio, y_ratio, width_ratio, height_ratio, updated_at)
             VALUES (?1, ?2, 0.1, 0.2, 0.3, 0)",
            (note_id, x),
        )
    }

    #[test]
    fn migrates_to_latest_version() {
        let db = open_test_db();
        let conn = db.connection().lock().unwrap();
        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, migrations::LATEST_VERSION);
    }

    #[test]
    fn migrations_are_idempotent() {
        let db = open_test_db();
        let mut conn = db.conn.into_inner().unwrap();
        migrations::run(&mut conn).expect("second run is a no-op");
    }

    #[test]
    fn refuses_newer_schema() {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "user_version", migrations::LATEST_VERSION + 1)
            .unwrap();
        let result = Database::from_connection(conn);
        assert!(matches!(
            result,
            Err(DbError::UnsupportedSchemaVersion { .. })
        ));
    }

    #[test]
    fn new_note_defaults_to_yellow() {
        let db = open_test_db();
        let conn = db.connection().lock().unwrap();
        conn.execute(
            "INSERT INTO notes (id, created_at, updated_at) VALUES ('n1', 0, 0)",
            [],
        )
        .unwrap();
        let color: String = conn
            .query_row("SELECT color FROM notes WHERE id = 'n1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(color, "yellow");
    }

    #[test]
    fn rejects_unknown_color() {
        let db = open_test_db();
        let conn = db.connection().lock().unwrap();
        assert!(insert_note(&conn, "n1", "blue").is_ok());
        assert!(insert_note(&conn, "n2", "neon").is_err());
    }

    #[test]
    fn rejects_out_of_range_ratios() {
        let db = open_test_db();
        let conn = db.connection().lock().unwrap();
        insert_note(&conn, "n1", "yellow").unwrap();
        insert_note(&conn, "n2", "yellow").unwrap();
        assert!(insert_window(&conn, "n1", 1.5).is_err());
        assert!(insert_window(&conn, "n1", -0.1).is_err());
        assert!(insert_window(&conn, "n2", 0.5).is_ok());
    }

    #[test]
    fn rejects_window_for_missing_note() {
        let db = open_test_db();
        let conn = db.connection().lock().unwrap();
        assert!(insert_window(&conn, "missing", 0.5).is_err());
    }

    #[test]
    fn deleting_note_removes_its_window_state() {
        let db = open_test_db();
        let conn = db.connection().lock().unwrap();
        insert_note(&conn, "n1", "yellow").unwrap();
        insert_window(&conn, "n1", 0.5).unwrap();
        conn.execute("DELETE FROM notes WHERE id = 'n1'", [])
            .unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM note_windows", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}
