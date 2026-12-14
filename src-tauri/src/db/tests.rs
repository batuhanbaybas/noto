use rusqlite::Connection;

use super::{Database, DbError, migrations};

fn open_test_db() -> Database {
    let conn = Connection::open_in_memory().expect("open in-memory db");
    Database::from_connection(conn).expect("migrate")
}

fn insert_note(conn: &Connection, id: &str, color: &str) -> rusqlite::Result<usize> {
    conn.execute(
        "INSERT INTO notes (id, color, created_at, updated_at) VALUES (?1, ?2, 0, 0)",
        (id, color),
    )
}

fn insert_window(conn: &Connection, note_id: &str, x: f64) -> rusqlite::Result<usize> {
    conn.execute(
        "INSERT INTO note_windows (note_id, x_ratio, y_ratio, width_ratio, height_ratio, updated_at)
         VALUES (?1, ?2, 0.1, 0.2, 0.3, 0)",
        (note_id, x),
    )
}

#[test]
fn migrates_to_latest_version() {
    let db = open_test_db();
    let conn = db.connection().lock().unwrap();
    let version: u32 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, migrations::LATEST_VERSION);
}

#[test]
fn migrations_are_idempotent() {
    let db = open_test_db();
    let mut conn = db.conn.into_inner().unwrap();
    migrations::run(&mut conn).expect("second run is a no-op");
}

#[test]
fn refuses_newer_schema() {
    let conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "user_version", migrations::LATEST_VERSION + 1)
        .unwrap();
    let result = Database::from_connection(conn);
    assert!(matches!(
        result,
        Err(DbError::UnsupportedSchemaVersion { .. })
    ));
}

#[test]
fn new_note_defaults_to_yellow() {
    let db = open_test_db();
    let conn = db.connection().lock().unwrap();
    conn.execute(
        "INSERT INTO notes (id, created_at, updated_at) VALUES ('n1', 0, 0)",
        [],
    )
    .unwrap();
    let color: String = conn
        .query_row("SELECT color FROM notes WHERE id = 'n1'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(color, "yellow");
}

#[test]
fn rejects_unknown_color() {
    let db = open_test_db();
    let conn = db.connection().lock().unwrap();
    assert!(insert_note(&conn, "n1", "blue").is_ok());
    assert!(insert_note(&conn, "n2", "neon").is_err());
}

#[test]
fn rejects_out_of_range_ratios() {
    let db = open_test_db();
    let conn = db.connection().lock().unwrap();
    insert_note(&conn, "n1", "yellow").unwrap();
    insert_note(&conn, "n2", "yellow").unwrap();
    assert!(insert_window(&conn, "n1", 1.5).is_err());
    assert!(insert_window(&conn, "n1", -0.1).is_err());
    assert!(insert_window(&conn, "n2", 0.5).is_ok());
}

#[test]
fn rejects_window_for_missing_note() {
    let db = open_test_db();
    let conn = db.connection().lock().unwrap();
    assert!(insert_window(&conn, "missing", 0.5).is_err());
}

#[test]
fn deleting_note_removes_its_window_state() {
    let db = open_test_db();
    let conn = db.connection().lock().unwrap();
    insert_note(&conn, "n1", "yellow").unwrap();
    insert_window(&conn, "n1", 0.5).unwrap();
    conn.execute("DELETE FROM notes WHERE id = 'n1'", [])
        .unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM note_windows", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn upgrading_from_v1_keeps_notes_and_their_colors() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    conn.execute_batch(migrations::MIGRATIONS[0]).unwrap();
    conn.pragma_update(None, "user_version", 1).unwrap();
    conn.execute(
        "INSERT INTO notes (id, content, color, created_at, updated_at)
         VALUES ('n1', 'hello', 'blue', 1, 1)",
        [],
    )
    .unwrap();

    migrations::run(&mut conn).unwrap();

    let (content, color): (String, String) = conn
        .query_row(
            "SELECT content, color FROM notes WHERE id = 'n1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((content.as_str(), color.as_str()), ("hello", "blue"));

    let dark: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM note_colors WHERE id IN ('charcoal','navy','forest','wine')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(dark, 4);
}

#[test]
fn rebuilding_note_windows_keeps_existing_rows() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    for sql in &migrations::MIGRATIONS[..3] {
        conn.execute_batch(sql).unwrap();
    }
    conn.pragma_update(None, "user_version", 3).unwrap();
    conn.execute(
        "INSERT INTO notes (id, content, color, created_at, updated_at) VALUES ('n1', '', 'blue', 1, 1)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO note_windows (note_id, x_ratio, y_ratio, width_ratio, height_ratio, always_on_top, updated_at)
         VALUES ('n1', 0.25, 0.5, 0.3, 0.4, 1, 7)",
        [],
    )
    .unwrap();

    migrations::run(&mut conn).unwrap();

    let (x, top): (f64, bool) = conn
        .query_row(
            "SELECT x_ratio, always_on_top FROM note_windows WHERE note_id = 'n1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((x, top), (0.25, true));
    // Geometry is optional now.
    conn.execute(
        "INSERT INTO notes (id, color, created_at, updated_at) VALUES ('n2', 'blue', 1, 1)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO note_windows (note_id, updated_at) VALUES ('n2', 1)",
        [],
    )
    .unwrap();
}
