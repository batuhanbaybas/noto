//! SQL for the floating button's saved state (`fab_state`).

use rusqlite::{Connection, OptionalExtension};

/// Where the user left the button, relative to a monitor's work area.
#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub monitor_name: Option<String>,
    pub x: f64,
    pub y: f64,
}

pub struct Saved {
    pub enabled: bool,
    pub position: Option<Position>,
}

/// Saved state, or the defaults (enabled, no position) on a fresh install.
pub fn load(conn: &Connection) -> rusqlite::Result<Saved> {
    let row = conn
        .query_row(
            "SELECT enabled, monitor_name, x, y FROM fab_state WHERE id = 1",
            [],
            |row| {
                let x: Option<f64> = row.get(2)?;
                let y: Option<f64> = row.get(3)?;
                Ok(Saved {
                    enabled: row.get(0)?,
                    position: x.zip(y).map(|(x, y)| Position {
                        monitor_name: row.get(1).ok().flatten(),
                        x,
                        y,
                    }),
                })
            },
        )
        .optional()?;
    Ok(row.unwrap_or(Saved {
        enabled: true,
        position: None,
    }))
}

pub fn set_enabled(conn: &Connection, enabled: bool) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO fab_state (id, enabled) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET enabled = excluded.enabled",
        [enabled],
    )?;
    Ok(())
}

pub fn save_position(conn: &Connection, position: &Position) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO fab_state (id, monitor_name, x, y) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT (id) DO UPDATE SET
             monitor_name = excluded.monitor_name, x = excluded.x, y = excluded.y",
        (&position.monitor_name, position.x, position.y),
    )?;
    Ok(())
}
