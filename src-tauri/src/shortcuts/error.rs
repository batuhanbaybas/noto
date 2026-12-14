//! Structured error returned to the frontend by shortcut commands.

use std::fmt;

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum ShortcutError {
    UnknownAction(String),
    Invalid(String),
    NeedsModifier(String),
    /// Another action of this app already uses the combination.
    Conflict(String),
    /// The OS or another app refused the combination.
    Unavailable(String),
    Database(String),
}

impl fmt::Display for ShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownAction(m)
            | Self::Invalid(m)
            | Self::NeedsModifier(m)
            | Self::Conflict(m)
            | Self::Unavailable(m)
            | Self::Database(m) => f.write_str(m),
        }
    }
}

impl From<rusqlite::Error> for ShortcutError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err.to_string())
    }
}
