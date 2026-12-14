//! "Recently Deleted" submenu: lists deleted notes and restores them on click.

use tauri::menu::{MenuItem, Submenu};
use tauri::{AppHandle, Wry};

use crate::notes;

const SUBMENU_ID: &str = "trash";
const RESTORE_PREFIX: &str = "restore:";

pub fn build(app: &AppHandle) -> tauri::Result<Submenu<Wry>> {
    let submenu = Submenu::with_id(app, SUBMENU_ID, "Recently Deleted", true)?;
    fill(app, &submenu)?;
    Ok(submenu)
}

/// Rebuilds the entries from the database. Called when the trash changes.
pub fn refresh(app: &AppHandle, submenu: &Submenu<Wry>) {
    let result = (|| -> tauri::Result<()> {
        for item in submenu.items()? {
            submenu.remove(&item)?;
        }
        fill(app, submenu)
    })();
    if let Err(err) = result {
        eprintln!("failed to refresh the Recently Deleted menu: {err}");
    }
}

fn fill(app: &AppHandle, submenu: &Submenu<Wry>) -> tauri::Result<()> {
    let deleted = notes::list_deleted(app).unwrap_or_else(|err| {
        eprintln!("failed to list deleted notes: {err}");
        Vec::new()
    });
    if deleted.is_empty() {
        let empty = MenuItem::with_id(app, "trash_empty", "No deleted notes", false, None::<&str>)?;
        return submenu.append(&empty);
    }
    for note in deleted {
        let id = format!("{RESTORE_PREFIX}{}", note.id);
        submenu.append(&MenuItem::with_id(
            app,
            id,
            &note.title,
            true,
            None::<&str>,
        )?)?;
    }
    Ok(())
}

/// Handles a click on a deleted-note entry. Returns false for other ids.
pub fn handle_event(app: &AppHandle, id: &str) -> bool {
    let Some(note_id) = id.strip_prefix(RESTORE_PREFIX) else {
        return false;
    };
    if let Err(err) = notes::restore_and_open(app, note_id) {
        eprintln!("failed to restore note: {err}");
    }
    true
}
