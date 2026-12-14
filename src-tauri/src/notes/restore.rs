//! Reopens notes when the app starts.

use tauri::{AppHandle, Manager};

use super::error::NoteError;
use super::service::lock_error;
use super::{repository, window_state};
use crate::db::Database;

/// Opens a window for every note that is not deleted, each with its saved
/// position, size, and pin state. A note that fails to open is skipped so one
/// problem cannot hide the others.
pub fn restore_notes(app: &AppHandle) -> Result<usize, NoteError> {
    let ids = {
        let db = app.state::<Database>();
        let conn = db.connection().lock().map_err(|_| lock_error())?;
        repository::list_live_ids(&conn)?
    };
    let mut opened = 0;
    for id in &ids {
        match window_state::open_saved(app, id) {
            Ok(()) => opened += 1,
            Err(err) => eprintln!("failed to restore note {id}: {err}"),
        }
    }
    Ok(opened)
}
