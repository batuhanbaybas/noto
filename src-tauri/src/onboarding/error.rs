//! Structured error returned to the frontend by tutorial commands.

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum TutorialError {
    Window(String),
    Note(String),
}

impl From<tauri::Error> for TutorialError {
    fn from(err: tauri::Error) -> Self {
        Self::Window(err.to_string())
    }
}
