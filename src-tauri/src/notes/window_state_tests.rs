use super::repository;
use super::window_state_repository as state;
use crate::db::Database;

#[test]
fn notes_are_not_pinned_until_set() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    assert!(!state::always_on_top(&conn, &note.id).unwrap());
}

#[test]
fn always_on_top_is_saved_and_can_be_changed_back() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();

    state::set_always_on_top(&conn, &note.id, true, 2).unwrap();
    assert!(state::always_on_top(&conn, &note.id).unwrap());

    state::set_always_on_top(&conn, &note.id, false, 3).unwrap();
    assert!(!state::always_on_top(&conn, &note.id).unwrap());
}

#[test]
fn the_setting_is_removed_with_the_note_and_unknown_notes_are_refused() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    state::set_always_on_top(&conn, &note.id, true, 2).unwrap();

    conn.execute("DELETE FROM notes WHERE id = ?1", [&note.id])
        .unwrap();

    assert!(!state::always_on_top(&conn, &note.id).unwrap());
    assert!(state::set_always_on_top(&conn, &"0".repeat(32), true, 3).is_err());
}
