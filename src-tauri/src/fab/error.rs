//! Structured error returned to the frontend by floating button commands.

use std::fmt;

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum FabError {
    Window(String),
    Database(String),
    /// The request itself is not acceptable (bad value from the frontend).
    Invalid(String),
}

impl fmt::Display for FabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Window(m) | Self::Database(m) | Self::Invalid(m) => f.write_str(m),
        }
    }
}

impl From<tauri::Error> for FabError {
    fn from(err: tauri::Error) -> Self {
        Self::Window(err.to_string())
    }
}

impl From<rusqlite::Error> for FabError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err.to_string())
    }
}
