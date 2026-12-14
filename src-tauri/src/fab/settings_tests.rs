use super::action::QuickAction;
use super::settings::{Corner, FabSettings};

#[test]
fn defaults_are_valid() {
    assert!(FabSettings::default().validate().is_ok());
}

#[test]
fn rejects_out_of_range_opacity() {
    for (idle, hover) in [(0, 100), (9, 100), (40, 101)] {
        let settings = FabSettings {
            idle_opacity: idle,
            hover_opacity: hover,
            ..FabSettings::default()
        };
        assert!(settings.validate().is_err(), "{idle}/{hover}");
    }
}

#[test]
fn an_empty_fan_is_allowed_but_duplicates_are_not() {
    let none = FabSettings {
        actions: vec![],
        ..FabSettings::default()
    };
    assert!(none.validate().is_ok());
    let twice = FabSettings {
        actions: vec![QuickAction::NewNote, QuickAction::NewNote],
        ..FabSettings::default()
    };
    assert!(twice.validate().is_err());
}

#[test]
fn corner_round_trips_through_its_name() {
    for corner in [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ] {
        assert_eq!(Corner::parse(corner.as_str()), Some(corner));
    }
    assert_eq!(Corner::parse("middle"), None);
}
