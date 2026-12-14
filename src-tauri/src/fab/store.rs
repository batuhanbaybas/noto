//! Database access shared by the floating button's modules.

use tauri::{AppHandle, Manager};

use super::error::FabError;
use super::repository as repo;
use super::settings::FabSettings;
use crate::db::Database;

pub fn with_db<T>(
    app: &AppHandle,
    f: impl FnOnce(&rusqlite::Connection) -> Result<T, FabError>,
) -> Result<T, FabError> {
    let db = app.state::<Database>();
    let conn = db
        .connection()
        .lock()
        .map_err(|_| FabError::Database("database lock poisoned".into()))?;
    f(&conn)
}

/// Whether the user wants the button shown (it is on by default).
pub fn is_enabled(app: &AppHandle) -> bool {
    with_db(app, |conn| Ok(repo::load(conn)?)).map_or(true, |saved| saved.enabled)
}

pub fn load_settings(app: &AppHandle) -> Result<FabSettings, FabError> {
    with_db(app, |conn| Ok(repo::load(conn)?.settings))
}
