use super::model::{matches_query, preview_of, title_of};
use super::repository;
use super::trash_repository::{self as trash, Removal};
use crate::db::Database;

const RET: i64 = 1_000;

fn db_with_note(content: &str) -> (Database, String) {
    let db = Database::open_in_memory().unwrap();
    let id = {
        let conn = db.connection().lock().unwrap();
        let note = repository::create(&conn, 1).unwrap();
        repository::update_content(&conn, &note.id, content, 2).unwrap();
        note.id
    };
    (db, id)
}

#[test]
fn deleting_a_note_with_content_moves_it_to_the_trash() {
    let (db, id) = db_with_note("# Shopping\n- milk");
    let conn = db.connection().lock().unwrap();

    assert_eq!(
        trash::delete_or_trash(&conn, &id, 10).unwrap(),
        Some(Removal::Trashed)
    );

    // Hidden from normal reads, listed in the trash, content intact.
    assert_eq!(repository::find(&conn, &id).unwrap(), None);
    let deleted = trash::list_deleted(&conn, "", RET, 10).unwrap();
    assert_eq!(
        (deleted[0].id.as_str(), deleted[0].title.as_str()),
        (id.as_str(), "Shopping")
    );
}

#[test]
fn restoring_brings_back_the_exact_content() {
    let (db, id) = db_with_note("keep me");
    let conn = db.connection().lock().unwrap();
    trash::delete_or_trash(&conn, &id, 10).unwrap();

    assert!(trash::restore(&conn, &id).unwrap());

    assert_eq!(
        repository::find(&conn, &id).unwrap().unwrap().content,
        "keep me"
    );
    assert!(trash::list_deleted(&conn, "", RET, 10).unwrap().is_empty());
    assert!(!trash::restore(&conn, &id).unwrap());
}

#[test]
fn a_save_in_flight_when_deleting_still_lands_in_the_trashed_note() {
    let (db, id) = db_with_note("old");
    let conn = db.connection().lock().unwrap();
    trash::delete_or_trash(&conn, &id, 10).unwrap();

    assert!(repository::update_content(&conn, &id, "newest", 11).unwrap());
    trash::restore(&conn, &id).unwrap();

    assert_eq!(
        repository::find(&conn, &id).unwrap().unwrap().content,
        "newest"
    );
}

#[test]
fn empty_notes_are_removed_for_good_with_their_window_state() {
    let (db, id) = db_with_note("  \n ");
    let conn = db.connection().lock().unwrap();
    conn.execute(
        "INSERT INTO note_windows (note_id, x_ratio, y_ratio, width_ratio, height_ratio, updated_at)
         VALUES (?1, 0.1, 0.1, 0.2, 0.2, 1)",
        [&id],
    )
    .unwrap();

    assert_eq!(
        trash::delete_or_trash(&conn, &id, 10).unwrap(),
        Some(Removal::Removed)
    );

    assert!(trash::list_deleted(&conn, "", RET, 10).unwrap().is_empty());
    let windows: i64 = conn
        .query_row("SELECT COUNT(*) FROM note_windows", [], |r| r.get(0))
        .unwrap();
    assert_eq!(windows, 0);
}

#[test]
fn deleting_twice_or_an_unknown_note_reports_nothing_to_delete() {
    let (db, id) = db_with_note("x");
    let conn = db.connection().lock().unwrap();
    trash::delete_or_trash(&conn, &id, 10).unwrap();

    assert_eq!(trash::delete_or_trash(&conn, &id, 11).unwrap(), None);
    assert_eq!(
        trash::delete_or_trash(&conn, &"0".repeat(32), 11).unwrap(),
        None
    );
}

#[test]
fn purge_removes_only_notes_deleted_before_the_cutoff() {
    let (db, old) = db_with_note("old");
    let conn = db.connection().lock().unwrap();
    let recent = repository::create(&conn, 1).unwrap().id;
    repository::update_content(&conn, &recent, "recent", 2).unwrap();
    let live = repository::create(&conn, 1).unwrap().id;
    repository::update_content(&conn, &live, "live", 2).unwrap();
    trash::delete_or_trash(&conn, &old, 100).unwrap();
    trash::delete_or_trash(&conn, &recent, 900).unwrap();

    assert_eq!(trash::purge_deleted_before(&conn, 500).unwrap(), 1);

    let left: Vec<String> = trash::list_deleted(&conn, "", RET, 10)
        .unwrap()
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(left, vec![recent]);
    assert!(repository::find(&conn, &live).unwrap().is_some());
}

#[test]
fn titles_use_the_first_meaningful_line() {
    assert_eq!(title_of("# Big title\nbody"), "Big title");
    assert_eq!(title_of("\n\n- [ ] call mum"), "call mum");
    assert_eq!(title_of("---"), "Untitled note");
    assert_eq!(title_of(&"a".repeat(40)), format!("{}…", "a".repeat(32)));
}

#[test]
fn listing_filters_by_query_and_reports_expiry() {
    let (db, a) = db_with_note("Grocery list\nmilk and eggs");
    let conn = db.connection().lock().unwrap();
    let b = repository::create(&conn, 1).unwrap().id;
    repository::update_content(&conn, &b, "Ödev: İSTANBUL gezisi", 2).unwrap();
    trash::delete_or_trash(&conn, &a, 100).unwrap();
    trash::delete_or_trash(&conn, &b, 200).unwrap();

    let all = trash::list_deleted(&conn, "", RET, 10).unwrap();
    assert_eq!(
        all.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        [b.as_str(), a.as_str()]
    );
    assert_eq!(all[1].expires_at, 100 + RET);
    assert_eq!(all[1].preview, "milk and eggs");

    let hit = trash::list_deleted(&conn, "  EGGS ", RET, 10).unwrap();
    assert_eq!(hit.len(), 1);
    assert_eq!(hit[0].id, a);
    assert_eq!(
        trash::list_deleted(&conn, "nothing", RET, 10)
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn purge_one_and_all_only_touch_trashed_notes() {
    let (db, a) = db_with_note("a");
    let conn = db.connection().lock().unwrap();
    let live = repository::create(&conn, 1).unwrap().id;
    repository::update_content(&conn, &live, "live", 2).unwrap();
    let c = repository::create(&conn, 1).unwrap().id;
    repository::update_content(&conn, &c, "c", 2).unwrap();
    trash::delete_or_trash(&conn, &a, 10).unwrap();
    trash::delete_or_trash(&conn, &c, 10).unwrap();

    assert!(!trash::purge_one(&conn, &live).unwrap());
    assert!(trash::purge_one(&conn, &a).unwrap());
    assert_eq!(trash::purge_all(&conn).unwrap(), 1);

    assert!(trash::list_deleted(&conn, "", RET, 10).unwrap().is_empty());
    assert!(repository::find(&conn, &live).unwrap().is_some());
}

#[test]
fn query_matching_is_unicode_case_insensitive() {
    assert!(matches_query("Çalışma ÖDEVİ", "çalışma"));
    assert!(matches_query("anything", "   "));
    assert!(!matches_query("abc", "xyz"));
}

#[test]
fn preview_skips_the_title_and_flattens_whitespace() {
    assert_eq!(preview_of("Title\n\n  one   two\nthree"), "one two three");
    assert_eq!(preview_of("Only title"), "");
}
