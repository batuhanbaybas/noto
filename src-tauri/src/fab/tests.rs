use super::layout::{Direction, default_rect, direction_for, expanded_rect};
use crate::geometry::Rect;

const AREA: Rect = Rect {
    x: 0,
    y: 0,
    width: 1000,
    height: 800,
};

fn at(x: i32, y: i32) -> Rect {
    Rect {
        x,
        y,
        width: 64,
        height: 64,
    }
}

#[test]
fn opens_toward_the_middle_of_the_screen() {
    assert_eq!(direction_for(at(10, 10), AREA), Direction { dx: 1, dy: 1 });
    assert_eq!(
        direction_for(at(900, 10), AREA),
        Direction { dx: -1, dy: 1 }
    );
    assert_eq!(
        direction_for(at(10, 700), AREA),
        Direction { dx: 1, dy: -1 }
    );
    assert_eq!(
        direction_for(at(900, 700), AREA),
        Direction { dx: -1, dy: -1 }
    );
}

#[test]
fn direction_respects_the_area_origin() {
    let second = Rect {
        x: 1000,
        y: 0,
        ..AREA
    };
    assert_eq!(direction_for(at(1010, 10), second).dx, 1);
    assert_eq!(direction_for(at(1900, 10), second).dx, -1);
}

#[test]
fn the_button_stays_put_when_the_window_grows() {
    let closed = at(900, 700);
    let open = expanded_rect(closed, 160, Direction { dx: -1, dy: -1 });
    assert_eq!((open.x, open.y), (804, 604));
    assert_eq!(open.x + open.width as i32, closed.x + closed.width as i32);
    assert_eq!(open.y + open.height as i32, closed.y + closed.height as i32);
    let open = expanded_rect(at(10, 10), 160, Direction { dx: 1, dy: 1 });
    assert_eq!((open.x, open.y), (10, 10));
}

#[test]
fn default_position_is_the_bottom_right_corner() {
    let rect = default_rect(AREA, 64, 24);
    assert_eq!((rect.x, rect.y), (912, 712));
}
