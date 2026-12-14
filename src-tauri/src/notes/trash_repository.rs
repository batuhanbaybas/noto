//! SQL for soft delete ("Recently Deleted"). Part of the notes repository layer.

use rusqlite::{Connection, OptionalExtension};

use super::model::{DeletedNote, title_of};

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

/// Most recently deleted notes first.
pub fn list_deleted(conn: &Connection, limit: u32) -> rusqlite::Result<Vec<DeletedNote>> {
    let mut stmt = conn.prepare(
        "SELECT id, content, deleted_at FROM notes
         WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |row| {
        Ok(DeletedNote {
            id: row.get(0)?,
            title: title_of(&row.get::<_, String>(1)?),
            deleted_at: row.get(2)?,
        })
    })?;
    rows.collect()
}

/// Permanently removes notes deleted before `cutoff_ms`. Returns how many.
pub fn purge_deleted_before(conn: &Connection, cutoff_ms: i64) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM notes WHERE deleted_at IS NOT NULL AND deleted_at < ?1",
        [cutoff_ms],
    )
}
