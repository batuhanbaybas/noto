//! SQL for device-specific note window settings (`note_windows`).

use rusqlite::{Connection, OptionalExtension};

/// Whether the note's window should stay above other windows. Notes that never
/// had a setting saved are not pinned.
pub fn always_on_top(conn: &Connection, note_id: &str) -> rusqlite::Result<bool> {
    let value: Option<bool> = conn
        .query_row(
            "SELECT always_on_top FROM note_windows WHERE note_id = ?1",
            [note_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value.unwrap_or(false))
}

/// Saves the setting, creating the row on first use. Fails with a foreign key
/// violation if the note does not exist.
pub fn set_always_on_top(
    conn: &Connection,
    note_id: &str,
    value: bool,
    now_ms: i64,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO note_windows (note_id, always_on_top, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (note_id) DO UPDATE
         SET always_on_top = excluded.always_on_top, updated_at = excluded.updated_at",
        (note_id, value, now_ms),
    )?;
    Ok(())
}
