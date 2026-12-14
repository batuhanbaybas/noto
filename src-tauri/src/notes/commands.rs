//! Thin Tauri command handlers for notes.

use tauri::AppHandle;

use super::error::NoteError;
use super::model::Note;
use super::{service, trash};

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
