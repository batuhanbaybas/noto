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

/// A note in "Recently Deleted", reduced to what the trash window needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedNote {
    pub id: String,
    pub title: String,
    /// Text after the title line, flattened to one line. May be empty.
    pub preview: String,
    pub color: String,
    /// Unix epoch milliseconds (UTC).
    pub deleted_at: i64,
    /// When the note is removed for good unless restored.
    pub expires_at: i64,
}

const TITLE_MAX_CHARS: usize = 32;

/// Short label for a note: its first non-empty line without markdown markers.
pub fn title_of(content: &str) -> String {
    let line = content
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let line = line.trim_start_matches(['#', '>', '-', '*', ' ']);
    let line = ["[ ]", "[x]", "[X]"]
        .iter()
        .find_map(|marker| line.strip_prefix(marker))
        .unwrap_or(line)
        .trim();
    if line.is_empty() {
        return "Untitled note".to_owned();
    }
    let mut title: String = line.chars().take(TITLE_MAX_CHARS).collect();
    if line.chars().count() > TITLE_MAX_CHARS {
        title.push('…');
    }
    title
}

const PREVIEW_MAX_CHARS: usize = 120;

/// The note text after its title line, collapsed to a single short line.
pub fn preview_of(content: &str) -> String {
    let rest: Vec<&str> = content
        .lines()
        .skip_while(|l| l.trim().is_empty())
        .skip(1)
        .collect();
    let flat = rest
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut preview: String = flat.chars().take(PREVIEW_MAX_CHARS).collect();
    if flat.chars().count() > PREVIEW_MAX_CHARS {
        preview.push('…');
    }
    preview
}

/// Lowercases for searching. Plain `to_lowercase` turns `İ` into `i` plus a
/// combining dot, so "LİSTE" would never match "liste"; the dot is dropped and
/// the dotless `ı` is treated as `i` so Turkish text matches either spelling.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| *c != '\u{307}')
        .map(|c| if c == 'ı' { 'i' } else { c })
        .collect()
}

/// Case-insensitive, Unicode-aware match of `query` against a note's text.
pub fn matches_query(content: &str, query: &str) -> bool {
    let query = query.trim();
    query.is_empty() || fold(content).contains(&fold(query))
}

/// A note as listed in "All Notes".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub color: String,
    /// Unix epoch milliseconds (UTC).
    pub updated_at: i64,
    /// False while the note's window is hidden.
    pub visible: bool,
}

impl NoteSummary {
    pub fn new(note: Note, visible: bool) -> Self {
        Self {
            title: title_of(&note.content),
            preview: preview_of(&note.content),
            id: note.id,
            color: note.color,
            updated_at: note.updated_at,
            visible,
        }
    }
}
