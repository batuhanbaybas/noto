use super::model::{Note, NoteSummary, matches_query};
use super::repository;
use super::trash_repository as trash;
use super::window_state_repository as state;
use crate::db::Database;

#[test]
fn notes_are_shown_by_default_and_hidden_state_is_remembered() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    assert!(state::is_open(&conn, &note.id).unwrap());

    state::set_open(&conn, &note.id, false, 2).unwrap();
    assert!(!state::is_open(&conn, &note.id).unwrap());

    state::set_open(&conn, &note.id, true, 3).unwrap();
    assert!(state::is_open(&conn, &note.id).unwrap());
}

#[test]
fn visibility_does_not_disturb_other_window_settings() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let note = repository::create(&conn, 1).unwrap();
    state::set_always_on_top(&conn, &note.id, true, 2).unwrap();

    state::set_open(&conn, &note.id, false, 3).unwrap();
    assert!(state::always_on_top(&conn, &note.id).unwrap());

    state::set_always_on_top(&conn, &note.id, false, 4).unwrap();
    assert!(!state::is_open(&conn, &note.id).unwrap());
    assert!(state::set_open(&conn, &"0".repeat(32), true, 5).is_err());
}

#[test]
fn live_notes_are_listed_newest_edit_first_without_deleted_ones() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();
    let older = repository::create(&conn, 1).unwrap().id;
    let newer = repository::create(&conn, 2).unwrap().id;
    let gone = repository::create(&conn, 3).unwrap().id;
    repository::update_content(&conn, &older, "older", 10).unwrap();
    repository::update_content(&conn, &newer, "newer", 20).unwrap();
    repository::update_content(&conn, &gone, "gone", 30).unwrap();
    trash::delete_or_trash(&conn, &gone, 40).unwrap();

    let ids: Vec<String> = repository::list_live(&conn)
        .unwrap()
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, vec![newer, older]);
}

#[test]
fn a_summary_has_a_title_preview_and_visibility() {
    let note = Note {
        id: "a".repeat(32),
        content: "# Groceries\n- milk\n- eggs".to_owned(),
        color: "blue".to_owned(),
        created_at: 1,
        updated_at: 7,
    };
    let summary = NoteSummary::new(note, false);
    assert_eq!(summary.title, "Groceries");
    assert_eq!(summary.preview, "- milk - eggs");
    assert_eq!((summary.updated_at, summary.visible), (7, false));
}

#[test]
fn search_matches_turkish_letters_whichever_way_they_are_typed() {
    assert!(matches_query("Alışveriş LİSTESİ", "listesi"));
    assert!(matches_query("Alışveriş listesi", "LİSTESİ"));
    assert!(matches_query("ISPARTA", "ısparta"));
    assert!(matches_query("ısparta", "ISPARTA"));
    assert!(matches_query("Çalışma ÖDEVİ", "çalışma"));
    assert!(!matches_query("liste", "listeler"));
}
