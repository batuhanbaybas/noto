//! Showing and hiding note windows, remembered per note so a hidden note stays
//! hidden after a restart.

use tauri::{AppHandle, Emitter, Manager};

use super::error::NoteError;
use super::model::is_valid_id;
use super::service::{lock_error, now_ms};
use super::window_state;
use super::window_state_repository as repo;
use crate::db::Database;
use crate::windows::note::{self, NOTES_CHANGED};

fn persist(app: &AppHandle, id: &str, open: bool) -> Result<(), NoteError> {
    if !is_valid_id(id) {
        return Err(NoteError::InvalidId(id.to_owned()));
    }
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    match repo::set_open(&conn, id, open, now_ms()) {
        Err(rusqlite::Error::SqliteFailure(err, _))
            if err.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Err(NoteError::NotFound(id.to_owned()))
        }
        other => Ok(other?),
    }
}

/// Shows or hides one note and remembers the choice.
pub fn set_visible(app: &AppHandle, id: &str, visible: bool) -> Result<(), NoteError> {
    persist(app, id, visible)?;
    note::set_visible(app, id, visible)?;
    let _ = app.emit(NOTES_CHANGED, "");
    Ok(())
}

/// Shows a note and remembers it. Opens its window first if it has none.
pub fn show(app: &AppHandle, id: &str) -> Result<(), NoteError> {
    persist(app, id, true)?;
    if note::open_note_ids(app).iter().any(|open| open == id) {
        note::set_visible(app, id, true)?;
        note::reveal(app, id);
        let _ = app.emit(NOTES_CHANGED, "");
        Ok(())
    } else {
        window_state::open_saved(app, id)
    }
}

/// Shows or hides every open note and remembers it.
pub fn set_all_visible(app: &AppHandle, visible: bool) {
    for id in note::open_note_ids(app) {
        if let Err(err) = persist(app, &id, visible)
            .and_then(|()| note::set_visible(app, &id, visible).map_err(NoteError::from))
        {
            eprintln!("failed to change visibility of {id}: {err}");
        }
    }
    let _ = app.emit(NOTES_CHANGED, "");
}

/// Hides all notes if any is visible, otherwise shows them all.
pub fn toggle_all(app: &AppHandle) {
    let any_visible = note::open_note_ids(app)
        .iter()
        .any(|id| note::is_visible(app, id));
    set_all_visible(app, !any_visible);
}
