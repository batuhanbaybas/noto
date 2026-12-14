//! Note use cases. Coordinates the repository and the native window layer.

use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

use super::error::NoteError;
use super::model::{Note, fits_limits, is_valid_id};
use super::repository;
use crate::db::Database;
use crate::windows;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn lock_error() -> NoteError {
    NoteError::Database("database lock poisoned".into())
}

/// Creates an empty note, persists it, and opens its window.
pub fn create_and_open(app: &AppHandle) -> Result<Note, NoteError> {
    let note = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repository::create(&conn, now_ms())?
    };
    windows::note::open(app, &note.id)?;
    Ok(note)
}

pub fn get(app: &AppHandle, id: &str) -> Result<Note, NoteError> {
    if !is_valid_id(id) {
        return Err(NoteError::InvalidId(id.to_owned()));
    }
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    repository::find(&conn, id)?.ok_or_else(|| NoteError::NotFound(id.to_owned()))
}

/// Persists the markdown source of a note.
pub fn update_content(app: &AppHandle, id: &str, content: &str) -> Result<(), NoteError> {
    if !is_valid_id(id) {
        return Err(NoteError::InvalidId(id.to_owned()));
    }
    if !fits_limits(content) {
        return Err(NoteError::ContentTooLarge(
            "note exceeds the maximum stored size".into(),
        ));
    }
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    if repository::update_content(&conn, id, content, now_ms())? {
        Ok(())
    } else {
        Err(NoteError::NotFound(id.to_owned()))
    }
}

/// Changes the color of a note. Unknown colors are refused by the database.
pub fn update_color(app: &AppHandle, id: &str, color: &str) -> Result<(), NoteError> {
    if !is_valid_id(id) {
        return Err(NoteError::InvalidId(id.to_owned()));
    }
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    match repository::update_color(&conn, id, color, now_ms()) {
        Ok(true) => Ok(()),
        Ok(false) => Err(NoteError::NotFound(id.to_owned())),
        Err(rusqlite::Error::SqliteFailure(err, _))
            if err.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Err(NoteError::InvalidColor(color.to_owned()))
        }
        Err(err) => Err(err.into()),
    }
}

/// Permanently deletes a note and closes its window.
pub fn delete(app: &AppHandle, id: &str) -> Result<(), NoteError> {
    if !is_valid_id(id) {
        return Err(NoteError::InvalidId(id.to_owned()));
    }
    {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        if !repository::delete(&conn, id)? {
            return Err(NoteError::NotFound(id.to_owned()));
        }
    }
    // The row is gone; closing the window is best effort and cannot lose data.
    windows::note::close(app, id);
    Ok(())
}
