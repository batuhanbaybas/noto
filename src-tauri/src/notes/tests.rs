use rusqlite::Connection;

use super::model::{DEFAULT_COLOR, fits_limits, is_valid_id};
use super::repository;
use crate::db::Database;

fn memory_db() -> Database {
    Database::open_in_memory().expect("in-memory database")
}

#[test]
fn create_persists_an_empty_default_note() {
    let db = memory_db();
    let conn: std::sync::MutexGuard<'_, Connection> = db.connection().lock().unwrap();

    let note = repository::create(&conn, 1_000).unwrap();

    assert!(is_valid_id(&note.id));
    assert_eq!(note.content, "");
    assert_eq!(note.color, DEFAULT_COLOR);
    assert_eq!((note.created_at, note.updated_at), (1_000, 1_000));
    assert_eq!(repository::find(&conn, &note.id).unwrap(), Some(note));
}

#[test]
fn created_notes_get_unique_ids() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    let a = repository::create(&conn, 1).unwrap();
    let b = repository::create(&conn, 1).unwrap();
    assert_ne!(a.id, b.id);
}

#[test]
fn find_returns_none_for_unknown_id() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    assert_eq!(repository::find(&conn, &"0".repeat(32)).unwrap(), None);
}

#[test]
fn id_validation_rejects_unsafe_values() {
    assert!(!is_valid_id(""));
    assert!(!is_valid_id("../../etc"));
    assert!(!is_valid_id(&"A".repeat(32)));
    assert!(is_valid_id(&"a1".repeat(16)));
}

#[test]
fn update_content_persists_text_and_bumps_updated_at() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1_000).unwrap();

    assert!(repository::update_content(&conn, &note.id, "# Title\n- [ ] todo", 2_000).unwrap());

    let saved = repository::find(&conn, &note.id).unwrap().unwrap();
    assert_eq!(saved.content, "# Title\n- [ ] todo");
    assert_eq!((saved.created_at, saved.updated_at), (1_000, 2_000));
}

#[test]
fn update_content_reports_missing_note() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    assert!(!repository::update_content(&conn, &"0".repeat(32), "x", 1).unwrap());
}

#[test]
fn storage_limit_counts_characters_not_bytes() {
    assert!(fits_limits(&"é".repeat(2_000)));
    assert!(!fits_limits(&"é".repeat(2_001)));
}

#[test]
fn update_color_changes_color_and_rejects_unknown_ones() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1_000).unwrap();

    assert!(repository::update_color(&conn, &note.id, "pink", 2_000).unwrap());
    let saved = repository::find(&conn, &note.id).unwrap().unwrap();
    assert_eq!((saved.color.as_str(), saved.updated_at), ("pink", 2_000));

    assert!(repository::update_color(&conn, &note.id, "chartreuse", 3_000).is_err());
    assert_eq!(
        repository::find(&conn, &note.id).unwrap().unwrap().color,
        "pink"
    );
}

#[test]
fn delete_removes_the_note_and_its_window_state() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    let other = repository::create(&conn, 1).unwrap();
    conn.execute(
        "INSERT INTO note_windows (note_id, x_ratio, y_ratio, width_ratio, height_ratio, updated_at)
         VALUES (?1, 0.1, 0.1, 0.2, 0.2, 1)",
        [&note.id],
    )
    .unwrap();

    assert!(repository::delete(&conn, &note.id).unwrap());

    assert_eq!(repository::find(&conn, &note.id).unwrap(), None);
    assert!(repository::find(&conn, &other.id).unwrap().is_some());
    let windows: i64 = conn
        .query_row("SELECT COUNT(*) FROM note_windows", [], |r| r.get(0))
        .unwrap();
    assert_eq!(windows, 0);
}

#[test]
fn delete_reports_missing_note_and_late_saves_cannot_resurrect_it() {
    let db = memory_db();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    assert!(repository::delete(&conn, &note.id).unwrap());

    assert!(!repository::delete(&conn, &note.id).unwrap());
    assert!(!repository::update_content(&conn, &note.id, "late", 2).unwrap());
    assert_eq!(repository::find(&conn, &note.id).unwrap(), None);
}
