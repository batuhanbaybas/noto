//! SQL for soft delete ("Recently Deleted"). Part of the notes repository layer.

use rusqlite::{Connection, OptionalExtension};

use super::model::{DeletedNote, matches_query, preview_of, title_of};

#[derive(Debug, PartialEq, Eq)]
pub enum Removal {
    /// Moved to "Recently Deleted"; can be restored.
    Trashed,
    /// Had no content, so it was removed for good (nothing to restore).
    Removed,
}

/// Deletes a note: non-empty notes go to the trash, empty ones are removed.
/// Returns `None` if there is no such (non-deleted) note.
pub fn delete_or_trash(
    conn: &Connection,
    id: &str,
    now_ms: i64,
) -> rusqlite::Result<Option<Removal>> {
    let tx = conn.unchecked_transaction()?;
    let content: Option<String> = tx
        .query_row(
            "SELECT content FROM notes WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |row| row.get(0),
        )
        .optional()?;

    let removal = match content {
        None => None,
        // `note_windows` goes with the row (ON DELETE CASCADE).
        Some(text) if text.trim().is_empty() => {
            tx.execute("DELETE FROM notes WHERE id = ?1", [id])?;
            Some(Removal::Removed)
        }
        Some(_) => {
            tx.execute(
                "UPDATE notes SET deleted_at = ?2 WHERE id = ?1",
                (id, now_ms),
            )?;
            Some(Removal::Trashed)
        }
    };
    tx.commit()?;
    Ok(removal)
}

/// Brings a trashed note back. Returns whether a note was restored.
pub fn restore(conn: &Connection, id: &str) -> rusqlite::Result<bool> {
    let changed = conn.execute(
        "UPDATE notes SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL",
        [id],
    )?;
    Ok(changed == 1)
}

/// Deleted notes whose text matches `query` (all of them if it is blank),
/// most recently deleted first. `retention_ms` fills in `expires_at`.
pub fn list_deleted(
    conn: &Connection,
    query: &str,
    retention_ms: i64,
    limit: usize,
) -> rusqlite::Result<Vec<DeletedNote>> {
    let mut stmt = conn.prepare(
        "SELECT id, content, color, deleted_at FROM notes
         WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
        ))
    })?;

    let mut notes = Vec::new();
    for row in rows {
        let (id, content, color, deleted_at) = row?;
        // Filtered here, not in SQL: SQLite's lower() only folds ASCII.
        if !matches_query(&content, query) {
            continue;
        }
        notes.push(DeletedNote {
            id,
            title: title_of(&content),
            preview: preview_of(&content),
            color,
            deleted_at,
            expires_at: deleted_at + retention_ms,
        });
        if notes.len() == limit {
            break;
        }
    }
    Ok(notes)
}

/// Permanently removes one trashed note. Live notes are never touched.
pub fn purge_one(conn: &Connection, id: &str) -> rusqlite::Result<bool> {
    let changed = conn.execute(
        "DELETE FROM notes WHERE id = ?1 AND deleted_at IS NOT NULL",
        [id],
    )?;
    Ok(changed == 1)
}

/// Permanently removes every trashed note. Returns how many.
pub fn purge_all(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM notes WHERE deleted_at IS NOT NULL", [])
}

/// Permanently removes notes deleted before `cutoff_ms`. Returns how many.
pub fn purge_deleted_before(conn: &Connection, cutoff_ms: i64) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM notes WHERE deleted_at IS NOT NULL AND deleted_at < ?1",
        [cutoff_ms],
    )
}
