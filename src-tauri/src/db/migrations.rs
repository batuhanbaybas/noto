//! Versioned schema migrations tracked with SQLite's `PRAGMA user_version`.
//!
//! Rules:
//! - Never edit a migration that has already shipped; append a new one.
//! - Each migration runs inside its own transaction together with the
//!   `user_version` bump, so a failed migration leaves the database untouched.

use rusqlite::{Connection, Transaction};

use super::DbError;

/// Ordered list of migrations. Index `i` upgrades the schema from version `i`
/// to version `i + 1`.
pub(super) const MIGRATIONS: &[&str] = &[
    // v1: notes, predefined colors, and device-specific window state.
    r#"
    -- Predefined note colors. The database stores only the color key; the
    -- actual color values belong to the frontend theme. New colors are added
    -- with an INSERT in a later migration (no table rebuild needed).
    CREATE TABLE note_colors (
        id         TEXT    PRIMARY KEY NOT NULL,
        sort_order INTEGER NOT NULL UNIQUE
    ) STRICT;

    INSERT INTO note_colors (id, sort_order) VALUES
        ('yellow', 0),
        ('pink',   1),
        ('green',  2),
        ('blue',   3),
        ('purple', 4),
        ('orange', 5),
        ('gray',   6);

    CREATE TABLE notes (
        id         TEXT    PRIMARY KEY NOT NULL,
        -- Serialized rich-text document produced by the editor.
        content    TEXT    NOT NULL DEFAULT '',
        color      TEXT    NOT NULL DEFAULT 'yellow'
                           REFERENCES note_colors (id)
                           ON UPDATE CASCADE ON DELETE RESTRICT,
        -- Unix epoch milliseconds (UTC).
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    ) STRICT;

    -- Window geometry is stored as ratios (0.0..=1.0) of the monitor's work
    -- area instead of pixels, so a note keeps its relative place when the
    -- resolution, scale factor, or monitor changes. This data is
    -- device-specific and must never be synced as note content.
    CREATE TABLE note_windows (
        note_id       TEXT    PRIMARY KEY NOT NULL
                              REFERENCES notes (id) ON DELETE CASCADE,
        -- Monitor the ratios are relative to. NULL or a monitor that is no
        -- longer connected falls back to the primary monitor.
        monitor_name  TEXT,
        x_ratio       REAL    NOT NULL CHECK (x_ratio      >= 0.0 AND x_ratio      <= 1.0),
        y_ratio       REAL    NOT NULL CHECK (y_ratio      >= 0.0 AND y_ratio      <= 1.0),
        width_ratio   REAL    NOT NULL CHECK (width_ratio  >  0.0 AND width_ratio  <= 1.0),
        height_ratio  REAL    NOT NULL CHECK (height_ratio >  0.0 AND height_ratio <= 1.0),
        always_on_top INTEGER NOT NULL DEFAULT 0 CHECK (always_on_top IN (0, 1)),
        -- Whether the window should be restored on the next app start.
        is_open       INTEGER NOT NULL DEFAULT 1 CHECK (is_open IN (0, 1)),
        updated_at    INTEGER NOT NULL
    ) STRICT;
    "#,
    // v2: dark note colors. The frontend theme pairs each key with a readable
    // text color, so only the key is stored. Existing notes keep their color.
    r#"
    INSERT INTO note_colors (id, sort_order) VALUES
        ('charcoal', 7),
        ('navy',     8),
        ('forest',   9),
        ('wine',    10);
    "#,
    // v3: soft delete. A non-NULL `deleted_at` (epoch ms) means the note is in
    // "Recently Deleted"; it is purged for good after the retention period.
    r#"
    ALTER TABLE notes ADD COLUMN deleted_at INTEGER;
    CREATE INDEX idx_notes_deleted_at ON notes (deleted_at)
        WHERE deleted_at IS NOT NULL;
    "#,
    // v4: window geometry becomes optional so device-specific window settings
    // (always on top) can be stored before a position has ever been saved.
    // SQLite cannot relax a NOT NULL constraint in place, so the table is
    // rebuilt and any existing rows are copied over unchanged.
    r#"
    ALTER TABLE note_windows RENAME TO note_windows_v1;

    CREATE TABLE note_windows (
        note_id       TEXT    PRIMARY KEY NOT NULL
                              REFERENCES notes (id) ON DELETE CASCADE,
        monitor_name  TEXT,
        x_ratio       REAL    CHECK (x_ratio      IS NULL OR (x_ratio      >= 0.0 AND x_ratio      <= 1.0)),
        y_ratio       REAL    CHECK (y_ratio      IS NULL OR (y_ratio      >= 0.0 AND y_ratio      <= 1.0)),
        width_ratio   REAL    CHECK (width_ratio  IS NULL OR (width_ratio  >  0.0 AND width_ratio  <= 1.0)),
        height_ratio  REAL    CHECK (height_ratio IS NULL OR (height_ratio >  0.0 AND height_ratio <= 1.0)),
        always_on_top INTEGER NOT NULL DEFAULT 0 CHECK (always_on_top IN (0, 1)),
        is_open       INTEGER NOT NULL DEFAULT 1 CHECK (is_open IN (0, 1)),
        updated_at    INTEGER NOT NULL
    ) STRICT;

    INSERT INTO note_windows
        SELECT note_id, monitor_name, x_ratio, y_ratio, width_ratio, height_ratio,
               always_on_top, is_open, updated_at
        FROM note_windows_v1;

    DROP TABLE note_windows_v1;
    "#,
    // v5: keyboard shortcut overrides, device-specific. A missing row means the
    // action uses its built-in default; a row with a NULL accelerator means the
    // user turned the shortcut off.
    r#"
    CREATE TABLE shortcuts (
        action      TEXT PRIMARY KEY NOT NULL,
        accelerator TEXT
    ) STRICT;
    "#,
    // v6: the floating button, device-specific. A single row; a missing row
    // means "enabled, at its default corner". The position is a ratio of the
    // monitor's work area, like note windows.
    r#"
    CREATE TABLE fab_state (
        id           INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
        enabled      INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
        monitor_name TEXT,
        x            REAL CHECK (x BETWEEN 0 AND 1),
        y            REAL CHECK (y BETWEEN 0 AND 1)
    ) STRICT;
    "#,
    // v7: floating button settings, chosen by the user. The button now sits in
    // a chosen corner, so `monitor_name`, `x` and `y` are no longer used (they
    // stay because SQLite cannot drop columns that have CHECK constraints).
    // A NULL color means "follow the app theme"; otherwise it is a `note_colors`
    // key, checked by the app. Opacity is a percentage. `actions` is a JSON
    // array of the fan's items, in display order.
    r#"
    ALTER TABLE fab_state ADD COLUMN corner TEXT NOT NULL DEFAULT 'bottom_right'
        CHECK (corner IN ('top_left', 'top_right', 'bottom_left', 'bottom_right'));
    ALTER TABLE fab_state ADD COLUMN color TEXT;
    ALTER TABLE fab_state ADD COLUMN idle_opacity INTEGER NOT NULL DEFAULT 40
        CHECK (idle_opacity BETWEEN 10 AND 100);
    ALTER TABLE fab_state ADD COLUMN hover_opacity INTEGER NOT NULL DEFAULT 100
        CHECK (hover_opacity BETWEEN 10 AND 100);
    ALTER TABLE fab_state ADD COLUMN actions TEXT NOT NULL DEFAULT
        '["new_note","all_notes","toggle_notes","recently_deleted","shortcuts"]';
    "#,
];

/// Schema version this build of the app expects.
pub const LATEST_VERSION: u32 = MIGRATIONS.len() as u32;

/// Applies all pending migrations. Refuses to touch a database created by a
/// newer app version so its data is never damaged by an older schema.
pub fn run(conn: &mut Connection) -> Result<(), DbError> {
    let current: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if current > LATEST_VERSION {
        return Err(DbError::UnsupportedSchemaVersion {
            found: current,
            supported: LATEST_VERSION,
        });
    }

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        apply(&tx, sql, index as u32 + 1)?;
        tx.commit()?;
    }

    Ok(())
}

fn apply(tx: &Transaction<'_>, sql: &str, version: u32) -> Result<(), DbError> {
    tx.execute_batch(sql)?;
    tx.pragma_update(None, "user_version", version)?;
    Ok(())
}
