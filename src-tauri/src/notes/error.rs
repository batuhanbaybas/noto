//! Structured error returned to the frontend by note commands.

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum NoteError {
    InvalidId(String),
    NotFound(String),
    ContentTooLarge(String),
    InvalidColor(String),
    Database(String),
    Window(String),
}

impl From<rusqlite::Error> for NoteError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err.to_string())
    }
}

impl From<tauri::Error> for NoteError {
    fn from(err: tauri::Error) -> Self {
        Self::Window(err.to_string())
    }
}

impl std::fmt::Display for NoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(m)
            | Self::NotFound(m)
            | Self::ContentTooLarge(m)
            | Self::InvalidColor(m)
            | Self::Database(m)
            | Self::Window(m) => f.write_str(m),
        }
    }
}
