//! SQL for shortcut overrides.

use std::collections::HashMap;

use rusqlite::Connection;

/// Saved overrides. `Some(None)` means the shortcut was turned off.
pub fn overrides(conn: &Connection) -> rusqlite::Result<HashMap<String, Option<String>>> {
    let mut stmt = conn.prepare("SELECT action, accelerator FROM shortcuts")?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

pub fn save(conn: &Connection, action: &str, accelerator: Option<&str>) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO shortcuts (action, accelerator) VALUES (?1, ?2)
         ON CONFLICT (action) DO UPDATE SET accelerator = excluded.accelerator",
        (action, accelerator),
    )?;
    Ok(())
}

/// Removes the override so the action goes back to its default.
pub fn clear(conn: &Connection, action: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM shortcuts WHERE action = ?1", [action])?;
    Ok(())
}
