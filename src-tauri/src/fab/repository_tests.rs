use super::repository::{load, save_settings, set_enabled};
use super::settings::{Corner, FabSettings};
use crate::db::Database;

fn db() -> Database {
    Database::open_in_memory().unwrap()
}

#[test]
fn a_fresh_database_gives_the_defaults() {
    let db = db();
    let conn = db.connection().lock().unwrap();
    let saved = load(&conn).unwrap();
    assert!(saved.enabled);
    assert_eq!(saved.settings, FabSettings::default());
}

#[test]
fn settings_round_trip_and_keep_the_enabled_flag() {
    let db = db();
    let conn = db.connection().lock().unwrap();
    set_enabled(&conn, false).unwrap();
    let settings = FabSettings {
        corner: Corner::TopLeft,
        color: Some("navy".into()),
        idle_opacity: 25,
        hover_opacity: 80,
        actions: vec![
            super::action::QuickAction::AllNotes,
            super::action::QuickAction::NewNote,
        ],
    };
    save_settings(&conn, &settings).unwrap();
    let saved = load(&conn).unwrap();
    assert!(!saved.enabled);
    assert_eq!(saved.settings, settings);
}

#[test]
fn an_unknown_color_is_rejected() {
    let db = db();
    let conn = db.connection().lock().unwrap();
    let settings = FabSettings {
        color: Some("not-a-color".into()),
        ..FabSettings::default()
    };
    assert!(save_settings(&conn, &settings).is_err());
}

#[test]
fn an_empty_fan_is_saved_and_loaded_as_empty() {
    let db = db();
    let conn = db.connection().lock().unwrap();
    let settings = FabSettings {
        actions: vec![],
        ..FabSettings::default()
    };
    save_settings(&conn, &settings).unwrap();
    assert!(load(&conn).unwrap().settings.actions.is_empty());
}

#[test]
fn a_removed_action_in_the_saved_list_is_skipped() {
    let db = db();
    let conn = db.connection().lock().unwrap();
    conn.execute(
        "INSERT INTO fab_state (id, actions) VALUES (1, ?1)",
        [r#"["new_note","shortcuts","all_notes"]"#],
    )
    .unwrap();
    let actions = load(&conn).unwrap().settings.actions;
    assert_eq!(
        actions,
        vec![
            super::action::QuickAction::NewNote,
            super::action::QuickAction::AllNotes
        ]
    );
}
