//! SQL for the floating button's saved state (`fab_state`).

use rusqlite::{Connection, OptionalExtension};

use super::action::QuickAction;
use super::error::FabError;
use super::settings::{Corner, FabSettings};

pub struct Saved {
    pub enabled: bool,
    pub settings: FabSettings,
}

/// Saved state, or the defaults (enabled, bottom-right) on a fresh install.
pub fn load(conn: &Connection) -> rusqlite::Result<Saved> {
    let row = conn
        .query_row(
            "SELECT enabled, corner, color, idle_opacity, hover_opacity, actions
             FROM fab_state WHERE id = 1",
            [],
            |row| {
                let defaults = FabSettings::default();
                let corner: String = row.get(1)?;
                let actions: String = row.get(5)?;
                Ok(Saved {
                    enabled: row.get(0)?,
                    settings: FabSettings {
                        corner: Corner::parse(&corner).unwrap_or(defaults.corner),
                        color: row.get(2)?,
                        idle_opacity: row.get(3)?,
                        hover_opacity: row.get(4)?,
                        actions: parse_actions(&actions).unwrap_or(defaults.actions),
                    },
                })
            },
        )
        .optional()?;
    Ok(row.unwrap_or(Saved {
        enabled: true,
        settings: FabSettings::default(),
    }))
}

/// `None` when the stored text is damaged; the caller then falls back to the
/// default items. An empty list is valid: the button then creates a note.
/// Entries this version does not know (for example an action that was removed
/// later) are skipped instead of discarding the whole list.
fn parse_actions(json: &str) -> Option<Vec<QuickAction>> {
    let entries: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    Some(
        entries
            .into_iter()
            .filter_map(|entry| serde_json::from_value(entry).ok())
            .collect(),
    )
}

pub fn set_enabled(conn: &Connection, enabled: bool) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO fab_state (id, enabled) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET enabled = excluded.enabled",
        [enabled],
    )?;
    Ok(())
}

/// Saves validated settings. The color must be a known note color.
pub fn save_settings(conn: &Connection, settings: &FabSettings) -> Result<(), FabError> {
    settings.validate()?;
    if let Some(color) = &settings.color {
        let known: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM note_colors WHERE id = ?1)",
            [color],
            |row| row.get(0),
        )?;
        if !known {
            return Err(FabError::Invalid(format!("unknown color: {color}")));
        }
    }
    let actions = serde_json::to_string(&settings.actions)
        .map_err(|err| FabError::Invalid(err.to_string()))?;
    conn.execute(
        "INSERT INTO fab_state (id, corner, color, idle_opacity, hover_opacity, actions)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (id) DO UPDATE SET
             corner = excluded.corner, color = excluded.color,
             idle_opacity = excluded.idle_opacity,
             hover_opacity = excluded.hover_opacity, actions = excluded.actions",
        (
            settings.corner.as_str(),
            &settings.color,
            settings.idle_opacity,
            settings.hover_opacity,
            actions,
        ),
    )?;
    Ok(())
}
