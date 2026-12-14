//! Soft delete use cases: delete, restore, list, and purge.

use tauri::{AppHandle, Emitter, Manager};

use super::error::NoteError;
use super::model::{DeletedNote, is_valid_id};
use super::service::{lock_error, now_ms};
use super::trash_repository as repo;
use super::window_state_repository;
use crate::db::Database;
use crate::windows;

/// Event emitted whenever "Recently Deleted" changes, so the tray can refresh.
pub const TRASH_CHANGED: &str = "notes:trash-changed";

/// Notes stay restorable this long before they are removed for good.
const RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// Safety cap on how many deleted notes one listing returns.
const LIST_LIMIT: usize = 1000;

fn check_id(id: &str) -> Result<(), NoteError> {
    if is_valid_id(id) {
        Ok(())
    } else {
        Err(NoteError::InvalidId(id.to_owned()))
    }
}

/// Deletes a note and closes its window. Notes with content can be restored.
pub fn delete(app: &AppHandle, id: &str) -> Result<(), NoteError> {
    check_id(id)?;
    let removal = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repo::delete_or_trash(&conn, id, now_ms())?
    };
    if removal.is_none() {
        return Err(NoteError::NotFound(id.to_owned()));
    }
    // The database is already updated; closing the window cannot lose data.
    windows::note::close(app, id);
    let _ = app.emit(TRASH_CHANGED, ());
    Ok(())
}

/// Restores a deleted note and opens its window.
pub fn restore_and_open(app: &AppHandle, id: &str) -> Result<(), NoteError> {
    check_id(id)?;
    let restored = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repo::restore(&conn, id)?
    };
    if !restored {
        return Err(NoteError::NotFound(id.to_owned()));
    }
    let _ = app.emit(TRASH_CHANGED, ());
    let pinned = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        window_state_repository::always_on_top(&conn, id)?
    };
    windows::note::open(app, id, pinned)?;
    Ok(())
}

/// Deleted notes matching `query` (blank matches all), newest first.
pub fn list_deleted(app: &AppHandle, query: &str) -> Result<Vec<DeletedNote>, NoteError> {
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    Ok(repo::list_deleted(&conn, query, RETENTION_MS, LIST_LIMIT)?)
}

/// Permanently deletes one trashed note.
pub fn purge(app: &AppHandle, id: &str) -> Result<(), NoteError> {
    check_id(id)?;
    let purged = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repo::purge_one(&conn, id)?
    };
    if !purged {
        return Err(NoteError::NotFound(id.to_owned()));
    }
    let _ = app.emit(TRASH_CHANGED, ());
    Ok(())
}

/// Permanently deletes every trashed note.
pub fn empty(app: &AppHandle) -> Result<usize, NoteError> {
    let count = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repo::purge_all(&conn)?
    };
    let _ = app.emit(TRASH_CHANGED, ());
    Ok(count)
}

/// Removes notes that have been in the trash longer than the retention period.
pub fn purge_expired(app: &AppHandle) -> Result<usize, NoteError> {
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    Ok(repo::purge_deleted_before(&conn, now_ms() - RETENTION_MS)?)
}
