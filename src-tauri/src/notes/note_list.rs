//! The "All Notes" listing.

use tauri::{AppHandle, Manager};

use super::error::NoteError;
use super::model::{NoteSummary, matches_query};
use super::repository;
use super::service::lock_error;
use crate::db::Database;
use crate::windows::note;

/// Safety cap on how many notes one listing returns.
const LIST_LIMIT: usize = 1000;

/// Notes that are not deleted and match `query` (blank matches all), most
/// recently edited first.
pub fn list(app: &AppHandle, query: &str) -> Result<Vec<NoteSummary>, NoteError> {
    let notes = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repository::list_live(&conn)?
    };
    Ok(notes
        .into_iter()
        // Filtered here, not in SQL: SQLite's lower() only folds ASCII.
        .filter(|n| matches_query(&n.content, query))
        .take(LIST_LIMIT)
        .map(|n| {
            let visible = note::is_visible(app, &n.id);
            NoteSummary::new(n, visible)
        })
        .collect())
}
