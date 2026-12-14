//! Thin Tauri command handlers for notes.

use tauri::AppHandle;

use super::error::NoteError;
use super::model::{DeletedNote, Note, NoteSummary};
use super::{note_list, service, trash, visibility, window_state};

#[tauri::command]
pub fn create_note(app: AppHandle) -> Result<Note, NoteError> {
    service::create_and_open(&app)
}

#[tauri::command]
pub fn get_note(app: AppHandle, id: String) -> Result<Note, NoteError> {
    service::get(&app, &id)
}

#[tauri::command]
pub fn update_note(app: AppHandle, id: String, content: String) -> Result<(), NoteError> {
    service::update_content(&app, &id, &content)
}

#[tauri::command]
pub fn set_note_color(app: AppHandle, id: String, color: String) -> Result<(), NoteError> {
    service::update_color(&app, &id, &color)
}

#[tauri::command]
pub fn delete_note(app: AppHandle, id: String) -> Result<(), NoteError> {
    trash::delete(&app, &id)
}

#[tauri::command]
pub fn list_deleted_notes(
    app: AppHandle,
    query: Option<String>,
) -> Result<Vec<DeletedNote>, NoteError> {
    trash::list_deleted(&app, query.as_deref().unwrap_or(""))
}

#[tauri::command]
pub fn restore_note(app: AppHandle, id: String) -> Result<(), NoteError> {
    trash::restore_and_open(&app, &id)
}

#[tauri::command]
pub fn purge_note(app: AppHandle, id: String) -> Result<(), NoteError> {
    trash::purge(&app, &id)
}

#[tauri::command]
pub fn empty_trash(app: AppHandle) -> Result<usize, NoteError> {
    trash::empty(&app)
}

#[tauri::command]
pub fn get_note_always_on_top(app: AppHandle, id: String) -> Result<bool, NoteError> {
    window_state::always_on_top(&app, &id)
}

#[tauri::command]
pub fn set_note_always_on_top(app: AppHandle, id: String, value: bool) -> Result<(), NoteError> {
    window_state::set_always_on_top(&app, &id, value)
}

#[tauri::command]
pub fn list_notes(app: AppHandle, query: Option<String>) -> Result<Vec<NoteSummary>, NoteError> {
    note_list::list(&app, query.as_deref().unwrap_or(""))
}

/// Shows a note's window (opening it if needed) and remembers that it is shown.
#[tauri::command]
pub fn show_note(app: AppHandle, id: String) -> Result<(), NoteError> {
    visibility::show(&app, &id)
}

/// Hides a note's window and remembers that it is hidden.
#[tauri::command]
pub fn hide_note(app: AppHandle, id: String) -> Result<(), NoteError> {
    visibility::set_visible(&app, &id, false)
}
