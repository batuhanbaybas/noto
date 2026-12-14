//! Database access shared by the floating button's modules.

use tauri::{AppHandle, Manager};

use super::error::FabError;
use super::repository as repo;
use crate::db::Database;

pub fn with_db<T>(
    app: &AppHandle,
    f: impl FnOnce(&rusqlite::Connection) -> rusqlite::Result<T>,
) -> Result<T, FabError> {
    let db = app.state::<Database>();
    let conn = db
        .connection()
        .lock()
        .map_err(|_| FabError::Database("database lock poisoned".into()))?;
    Ok(f(&conn)?)
}

/// Whether the user wants the button shown (it is on by default).
pub fn is_enabled(app: &AppHandle) -> bool {
    with_db(app, repo::load).map_or(true, |saved| saved.enabled)
}
