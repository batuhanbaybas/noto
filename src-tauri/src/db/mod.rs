//! SQLite connection setup and schema migrations.
//!
//! This module only owns the connection and the schema. Feature repositories
//! build on top of [`Database`] and are the only place SQL queries may live.

mod error;
mod migrations;

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

pub use error::DbError;

const DATABASE_FILE_NAME: &str = "noto.db";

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

    /// In-memory database with the full schema, for repository tests.
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, DbError> {
        Self::from_connection(Connection::open_in_memory()?)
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
