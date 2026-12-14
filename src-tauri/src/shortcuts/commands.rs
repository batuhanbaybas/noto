//! Thin Tauri command handlers for shortcuts.

use tauri::AppHandle;

use super::bindings::{self, Binding};
use super::error::ShortcutError;
use super::service;

#[tauri::command]
pub fn list_shortcuts(app: AppHandle) -> Result<Vec<Binding>, ShortcutError> {
    bindings::bindings(&app)
}

#[tauri::command]
pub fn set_shortcut(
    app: AppHandle,
    action: String,
    accelerator: Option<String>,
) -> Result<Vec<Binding>, ShortcutError> {
    service::set(&app, &action, accelerator)
}

#[tauri::command]
pub fn reset_shortcut(app: AppHandle, action: String) -> Result<Vec<Binding>, ShortcutError> {
    service::reset(&app, &action)
}

/// Pauses all shortcuts while the user records a new one.
#[tauri::command]
pub fn suspend_shortcuts(app: AppHandle) {
    service::suspend(&app);
}

/// Turns the shortcuts back on after recording.
#[tauri::command]
pub fn resume_shortcuts(app: AppHandle) -> Result<(), ShortcutError> {
    bindings::register_all(&app)
}
