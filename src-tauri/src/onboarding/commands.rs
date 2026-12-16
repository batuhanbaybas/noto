//! Thin Tauri command handlers for the tutorial. Commands that create windows
//! are async: building a window in a sync command deadlocks on Windows.

use serde::Serialize;
use tauri::AppHandle;

use super::error::TutorialError;
use crate::windows::tutorial;

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Windows,
    Linux,
}

#[tauri::command]
pub fn tutorial_get_platform() -> Platform {
    if cfg!(target_os = "macos") {
        Platform::Macos
    } else if cfg!(target_os = "windows") {
        Platform::Windows
    } else {
        Platform::Linux
    }
}

#[tauri::command]
pub async fn tutorial_open(app: AppHandle) -> Result<(), TutorialError> {
    Ok(tutorial::open(&app)?)
}

/// Closes the tutorial, first opening a new note if the user asked for one.
/// If the note cannot be created the tutorial stays open to show the error.
#[tauri::command]
pub async fn tutorial_finish(app: AppHandle, create_note: bool) -> Result<(), TutorialError> {
    if create_note {
        crate::notes::create_and_open(&app).map_err(|err| TutorialError::Note(err.to_string()))?;
    }
    Ok(tutorial::close(&app)?)
}
