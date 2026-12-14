//! Use cases for device-specific note window settings.

use tauri::{AppHandle, Emitter, Manager};

use super::error::NoteError;
use super::model::is_valid_id;
use super::service::{lock_error, now_ms};
use super::window_state_repository as repo;
use crate::db::Database;
use crate::geometry::WindowGeometry;
use crate::windows::note::{self, NOTES_CHANGED, OpenOptions};

fn check_id(id: &str) -> Result<(), NoteError> {
    if is_valid_id(id) {
        Ok(())
    } else {
        Err(NoteError::InvalidId(id.to_owned()))
    }
}

pub fn always_on_top(app: &AppHandle, id: &str) -> Result<bool, NoteError> {
    check_id(id)?;
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    Ok(repo::always_on_top(&conn, id)?)
}

/// Saves the setting, applies it to the open window, and tells the tray and
/// other windows so their pin state follows.
pub fn set_always_on_top(app: &AppHandle, id: &str, value: bool) -> Result<(), NoteError> {
    check_id(id)?;
    {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        match repo::set_always_on_top(&conn, id, value, now_ms()) {
            Ok(()) => {}
            Err(rusqlite::Error::SqliteFailure(err, _))
                if err.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                return Err(NoteError::NotFound(id.to_owned()));
            }
            Err(err) => return Err(err.into()),
        }
    }
    note::set_always_on_top(app, id, value)?;
    let _ = app.emit(NOTES_CHANGED, "");
    Ok(())
}

/// Sets the same value on every open note window (the tray toggle).
pub fn set_all_always_on_top(app: &AppHandle, value: bool) {
    for id in note::open_note_ids(app) {
        if let Err(err) = set_always_on_top(app, &id, value) {
            eprintln!("failed to update always on top for {id}: {err}");
        }
    }
}

pub fn save_geometry(
    app: &AppHandle,
    id: &str,
    geometry: &WindowGeometry,
) -> Result<(), NoteError> {
    check_id(id)?;
    let db = app.state::<Database>();
    let conn = db.connection().lock().map_err(|_| lock_error())?;
    Ok(repo::save_geometry(&conn, id, geometry, now_ms())?)
}

/// Opens a note's window with the position, size, pin state, and visibility
/// saved for it. A note the user had hidden is created hidden.
pub fn open_saved(app: &AppHandle, id: &str) -> Result<(), NoteError> {
    check_id(id)?;
    let (always_on_top, geometry, visible) = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        (
            repo::always_on_top(&conn, id)?,
            repo::geometry(&conn, id)?,
            repo::is_open(&conn, id)?,
        )
    };
    let options = OpenOptions {
        always_on_top,
        geometry: geometry.as_ref(),
        visible,
    };
    note::open(app, id, &options)?;
    Ok(())
}

/// Pins every open note if any is not pinned, otherwise unpins them all.
pub fn toggle_all_always_on_top(app: &AppHandle) {
    let pin = !note::all_always_on_top(app, None);
    set_all_always_on_top(app, pin);
}
