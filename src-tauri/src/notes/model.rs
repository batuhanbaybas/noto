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

/// Upper bound for the stored markdown source (characters). This is only a
/// storage and IPC guard against huge payloads. The product limits (visible
/// characters and lines, which keep a note readable without scrolling) depend on
/// the rendered document and are enforced by the editor; see
/// `features/notes/schemas/noteLimits.ts`.
pub const MAX_CONTENT_CHARS: usize = 2_000;

/// Returns true if `content` is within the storage limit.
pub fn fits_limits(content: &str) -> bool {
    content.chars().count() <= MAX_CONTENT_CHARS
}
