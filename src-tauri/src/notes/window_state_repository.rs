//! SQL for device-specific note window settings (`note_windows`).

use rusqlite::{Connection, OptionalExtension};

use crate::geometry::{Ratios, WindowGeometry};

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

/// The saved position and size, or `None` if none was saved yet.
pub fn geometry(conn: &Connection, note_id: &str) -> rusqlite::Result<Option<WindowGeometry>> {
    let row = conn
        .query_row(
            "SELECT monitor_name, x_ratio, y_ratio, width_ratio, height_ratio
             FROM note_windows WHERE note_id = ?1",
            [note_id],
            |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, Option<f64>>(1)?,
                    row.get::<_, Option<f64>>(2)?,
                    row.get::<_, Option<f64>>(3)?,
                    row.get::<_, Option<f64>>(4)?,
                ))
            },
        )
        .optional()?;
    Ok(match row {
        Some((monitor_name, Some(x), Some(y), Some(width), Some(height))) => Some(WindowGeometry {
            monitor_name,
            ratios: Ratios {
                x,
                y,
                width,
                height,
            },
        }),
        _ => None,
    })
}

/// Saves the position and size, keeping the other window settings. Fails with a
/// foreign key violation if the note does not exist.
pub fn save_geometry(
    conn: &Connection,
    note_id: &str,
    geometry: &WindowGeometry,
    now_ms: i64,
) -> rusqlite::Result<()> {
    let r = &geometry.ratios;
    conn.execute(
        "INSERT INTO note_windows
             (note_id, monitor_name, x_ratio, y_ratio, width_ratio, height_ratio, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT (note_id) DO UPDATE SET
             monitor_name = excluded.monitor_name, x_ratio = excluded.x_ratio,
             y_ratio = excluded.y_ratio, width_ratio = excluded.width_ratio,
             height_ratio = excluded.height_ratio, updated_at = excluded.updated_at",
        (
            note_id,
            &geometry.monitor_name,
            r.x,
            r.y,
            r.width,
            r.height,
            now_ms,
        ),
    )?;
    Ok(())
}

/// Whether the note's window should be shown at launch. A note that never had
/// a setting saved is shown.
pub fn is_open(conn: &Connection, note_id: &str) -> rusqlite::Result<bool> {
    let value: Option<bool> = conn
        .query_row(
            "SELECT is_open FROM note_windows WHERE note_id = ?1",
            [note_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value.unwrap_or(true))
}

/// Saves whether the window is shown. Fails with a foreign key violation if
/// the note does not exist.
pub fn set_open(conn: &Connection, note_id: &str, open: bool, now_ms: i64) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO note_windows (note_id, is_open, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (note_id) DO UPDATE
         SET is_open = excluded.is_open, updated_at = excluded.updated_at",
        (note_id, open, now_ms),
    )?;
    Ok(())
}
