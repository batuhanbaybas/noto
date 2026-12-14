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

fn sample_geometry() -> crate::geometry::WindowGeometry {
    use crate::geometry::{Ratios, WindowGeometry};
    WindowGeometry {
        monitor_name: Some("DELL U2720Q".to_owned()),
        ratios: Ratios {
            x: 0.25,
            y: 0.1,
            width: 0.2,
            height: 0.4,
        },
    }
}

#[test]
fn geometry_is_saved_per_note_and_updated_in_place() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    assert_eq!(state::geometry(&conn, &note.id).unwrap(), None);

    state::save_geometry(&conn, &note.id, &sample_geometry(), 2).unwrap();
    assert_eq!(
        state::geometry(&conn, &note.id).unwrap(),
        Some(sample_geometry())
    );

    let mut moved = sample_geometry();
    moved.ratios.x = 0.5;
    state::save_geometry(&conn, &note.id, &moved, 3).unwrap();
    assert_eq!(state::geometry(&conn, &note.id).unwrap(), Some(moved));
}

#[test]
fn saving_geometry_and_always_on_top_do_not_overwrite_each_other() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();

    // Pinned first: the row has no geometry yet.
    state::set_always_on_top(&conn, &note.id, true, 2).unwrap();
    assert_eq!(state::geometry(&conn, &note.id).unwrap(), None);

    state::save_geometry(&conn, &note.id, &sample_geometry(), 3).unwrap();
    assert!(state::always_on_top(&conn, &note.id).unwrap());

    state::set_always_on_top(&conn, &note.id, false, 4).unwrap();
    assert_eq!(
        state::geometry(&conn, &note.id).unwrap(),
        Some(sample_geometry())
    );
}

#[test]
fn geometry_for_an_unknown_note_is_refused() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    assert!(state::save_geometry(&conn, &"0".repeat(32), &sample_geometry(), 1).is_err());
}

#[test]
fn only_live_notes_are_restored_at_startup() {
    use super::trash_repository as trash;
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let keep = repository::create(&conn, 1).unwrap().id;
    let gone = repository::create(&conn, 2).unwrap().id;
    repository::update_content(&conn, &gone, "text", 3).unwrap();
    trash::delete_or_trash(&conn, &gone, 4).unwrap();

    assert_eq!(repository::list_live_ids(&conn).unwrap(), vec![keep]);
}
