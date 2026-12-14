use super::accelerator::parse;
use super::action::Action;
use super::error::ShortcutError;
use super::repository as repo;
use crate::db::Database;

#[test]
fn defaults_are_valid_and_do_not_collide() {
    let mut ids = Vec::new();
    for action in Action::ALL {
        let shortcut = parse(action.default_accelerator()).expect("valid default");
        ids.push(shortcut.id());
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), Action::ALL.len());
}

#[test]
fn action_ids_round_trip() {
    for action in Action::ALL {
        assert_eq!(Action::from_id(action.id()), Some(action));
    }
    assert_eq!(Action::from_id("nope"), None);
}

#[test]
fn accelerators_need_a_real_modifier_and_a_valid_key() {
    assert!(parse("Control+Alt+N").is_ok());
    assert!(parse("Super+Shift+Digit1").is_ok());
    assert!(parse("Alt+F12").is_ok());
    assert!(matches!(parse("N"), Err(ShortcutError::NeedsModifier(_))));
    assert!(matches!(
        parse("Shift+N"),
        Err(ShortcutError::NeedsModifier(_))
    ));
    assert!(matches!(
        parse("Ctrl+Nonsense"),
        Err(ShortcutError::Invalid(_))
    ));
    assert!(matches!(parse("Ctrl+A+B"), Err(ShortcutError::Invalid(_))));
    assert!(matches!(parse(""), Err(ShortcutError::Invalid(_))));
}

#[test]
fn different_spellings_of_the_same_combination_are_equal() {
    let a = parse("Control+Alt+N").unwrap();
    let b = parse("ctrl+option+KeyN").unwrap();
    assert_eq!(a.id(), b.id());
}

#[test]
fn overrides_can_be_saved_turned_off_and_cleared() {
    let db = Database::open_in_memory().unwrap();
    let conn = db.connection().lock().unwrap();

    repo::save(&conn, "new_note", Some("Control+Alt+M")).unwrap();
    repo::save(&conn, "toggle_notes", None).unwrap();
    let saved = repo::overrides(&conn).unwrap();
    assert_eq!(saved["new_note"].as_deref(), Some("Control+Alt+M"));
    assert_eq!(saved["toggle_notes"], None);

    repo::save(&conn, "new_note", Some("Control+Alt+K")).unwrap();
    repo::clear(&conn, "toggle_notes").unwrap();
    let saved = repo::overrides(&conn).unwrap();
    assert_eq!(saved["new_note"].as_deref(), Some("Control+Alt+K"));
    assert!(!saved.contains_key("toggle_notes"));
}
