//! Note data types shared with the frontend. No SQL and no Tauri here.

use serde::Serialize;

/// Color key a new note starts with. Must exist in `note_colors`.
pub const DEFAULT_COLOR: &str = "yellow";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    /// 32 lowercase hex characters; also used in the window label and route.
    pub id: String,
    pub content: String,
    pub color: String,
    /// Unix epoch milliseconds (UTC).
    pub created_at: i64,
    pub updated_at: i64,
}

/// Returns true for ids produced by the repository. Anything else coming from
/// the frontend is rejected before it can reach a window label or a query.
pub fn is_valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A note is a short sticky note, not a document. These bounds keep it readable
/// without scrolling in the default window and guard the database and IPC
/// against huge payloads. Keep in sync with `features/notes/schemas/noteLimits.ts`.
pub const MAX_CONTENT_CHARS: usize = 200;
pub const MAX_CONTENT_LINES: usize = 10;

/// Returns true if `content` is within the character and line limits.
pub fn fits_limits(content: &str) -> bool {
    content.chars().count() <= MAX_CONTENT_CHARS && content.split('\n').count() <= MAX_CONTENT_LINES
}
